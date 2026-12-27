"""Offline media boundary test. Requires Python 3.10+, FFmpeg with libx264, and ffprobe."""
import array
import json
import math
import pathlib
import subprocess
import sys
import tempfile
import time

RATE = 48000
SECONDS = 8
EXPECTED = {
    "visuals": {"h264"},
    "main": {"aac"},
    "both": {"h264", "aac"},
}


def run(*cmd):
    return subprocess.run(cmd, check=True, stdout=subprocess.PIPE).stdout


def require(condition, detail):
    if not condition:
        raise RuntimeError(detail)


def split_fixture(folder, executable):
    raw = run(str(pathlib.Path(executable).resolve()))
    require(len(raw) == SECONDS * RATE * 16, "expected four channels of float32")
    frames = array.array("f")
    frames.frombytes(raw)
    for name, start in (("main", 0), ("pfl", 2)):
        pair = array.array("f", [0.0]) * (RATE * SECONDS * 2)
        pair[0::2], pair[1::2] = frames[start::4], frames[start+1::4]
        (folder / (name + ".raw")).write_bytes(pair.tobytes())


def encode(folder, mode, inject=False):
    # These are routing markers, not music. Source 0 is the public image,
    # 1 is Master, 2 is private PFL. Never rely on automatic track selection.
    prefix = "wrong" if inject else mode
    playlist = folder / (prefix + ".m3u8")
    cmd = ["ffmpeg", "-nostdin", "-v", "error"]
    cmd += ["-f", "lavfi", "-i", f"testsrc2=size=1280x720:rate=30:duration={SECONDS}"]
    for marker, hz in (("main", 997), ("pfl", 3023)):
        raw = folder / (marker + ".raw")
        if raw.exists():
            cmd += ["-f", "f32le", "-ar", str(RATE), "-ac", "2", "-i", str(raw)]
        else:
            cmd += ["-f", "lavfi", "-i", f"sine=frequency={hz}:sample_rate={RATE}:duration={SECONDS}"]
    if mode != "main":
        cmd += ["-map", "0:v:0", "-c:v", "libx264", "-pix_fmt", "yuv420p",
                "-preset", "veryfast", "-threads", "3", "-g", "30",
                "-sc_threshold", "0", "-bf", "0"]
    if mode != "visuals":
        cmd += ["-map", "2:a:0" if inject else "1:a:0", "-c:a", "aac", "-b:a", "160k", "-ac", "2"]
    else:
        cmd += ["-an"]
    start = time.monotonic()
    run(*cmd, "-f", "hls", "-hls_time", "1", "-hls_list_size", "0",
        "-hls_segment_filename", str(folder / (prefix + "-%03d.ts")), str(playlist))
    return playlist, time.monotonic() - start


def verify(playlist, mode):
    files = [playlist.parent / s for s in playlist.read_text().splitlines()
             if s.endswith(".ts")]
    require(len(files) >= 2, "expected segmented media")
    for path in files:
        result = json.loads(run("ffprobe", "-v", "error", "-show_streams",
                                "-of", "json", str(path)))
        streams = result["streams"]
        names = [s["codec_name"] for s in streams]
        require(set(names) == EXPECTED[mode] and len(names) == len(EXPECTED[mode]),
                (path.name, names))
        for stream in streams:
            if stream["codec_type"] == "audio":
                require(stream["channels"] == 2, "expected stereo")
    if mode == "visuals":
        return f"{len(files)} segments, video only"
    # Check each decoded channel separately to detect a cue leak on either side.
    data = array.array("f")
    data.frombytes(run("ffmpeg", "-v", "error", "-i", str(playlist), "-map", "0:a:0",
                       "-ar", str(RATE), "-f", "f32le", "-"))
    if sys.byteorder == "big":
        data.byteswap()
    require(len(data) >= 2 * RATE * (SECONDS - 1), "short audio")
    def power_at(channel, hz):
        # Goertzel power for one exact frequency.
        coeff = 2 * math.cos(2 * math.pi * hz / RATE)
        a = b = 0.0
        for sample in channel:
            a, b = sample + coeff * a - b, a
        return a*a + b*b - coeff*a*b

    worst = -math.inf
    for side in range(2):
        for second in range(1, SECONDS - 1):
            audio = data[second*RATE*2+side:(second+1)*RATE*2:2]
            master = power_at(audio, 997)
            cue = power_at(audio, 3023)
            require(master > 1e5, "master missing")
            worst = max(worst, 10 * math.log10(max(cue, 1e-20) / master))
    require(worst < -60, f"PFL marker too high: {worst:.1f} dB")
    return f"{len(files)} segments, worst PFL marker {worst:.1f} dB relative to Master"


if __name__ == "__main__":
    with tempfile.TemporaryDirectory() as tmp:
        if len(sys.argv) > 1:
            split_fixture(pathlib.Path(tmp), sys.argv[1])
        for option in EXPECTED:
            output, elapsed = encode(pathlib.Path(tmp), option)
            print(f"{option}: {verify(output, option)}, {SECONDS / elapsed:.2f}x offline encode")

        # Negative control: an intentional swap must fail the same check.
        wrong, _ = encode(pathlib.Path(tmp), "main", inject=True)
        try:
            verify(wrong, "main")
        except RuntimeError as err:
            if "master missing" not in str(err) and "PFL marker too high" not in str(err):
                raise
            print("negative control: incorrect headphone mapping rejected")
        else:
            raise RuntimeError("incorrect headphone mapping escaped detection")
