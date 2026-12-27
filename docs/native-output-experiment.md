# AeonDJ output experiment

**Question.** Can a small native mixer separate the public program from headphones, consume MIDI and feed the media formats needed for wireless output without depending on a UI framework?

**Decision under test.** Keep the sample path independent of the window. Try the same Rust engine behind a thin desktop UI before committing to the production shell. Send control events and meter snapshots across the UI boundary. Keep audio buffers, disk access, MIDI discovery and video encoding off that boundary. The experiment leaves the Electron vs Tauri decision open.

## Reproduce the desktop probe

From `spikes/native`, use stable Rust and Cargo. The probe targets Windows and macOS. By default it lists device names, channel counts, sample formats and MIDI ports locally. It does not record inputs, transmit device information or play tones.

| Command | What it tests |
| --- | --- |
| `cargo test` | Stereo separation, pre-fader isolation, all 128 values of a test MIDI CC, rejected messages and an eight-second sample-indexed equal-power fade |
| `cargo run --release` | CPAL device capabilities and midir port enumeration |
| `cargo run --release -- silent 0 1` | Two concurrent output callbacks, one second of warm-up and eight seconds of counting. Substitute the current output indices. Use one index to test a single endpoint. |
| `cargo run --release -- loopback` | macOS only. Send CC 16 through a dedicated virtual CoreMIDI source, then verify every value in order. |
| `cargo run --release -- listen 0` | Count messages from a selected MIDI input for ten seconds. Move a fader during the test. No payloads are printed. |

The branch workflow uploads an unsigned command-line build and its resolved Cargo.lock for each successful desktop job. The same arguments work on the executable. Use only a build for your OS and CPU. Device indices reflect the current enumeration order. Recheck them after hot-plugging devices.

The silent test requires 48 kHz float32 output with at least two channels. It exercises independent callback scheduling, runs mix arithmetic and fills each hardware buffer with silence. It cannot measure analog signal quality, sample alignment between interfaces, physical latency or actual channel wiring. An eight-second count is a liveness check only. Production support for two clocks needs a shared timeline, bounded buffers and drift correction.

## Wireless media boundary

From the repository root with Python 3, FFmpeg (including libx264) and ffprobe installed:

```sh
rustc --edition 2021 spikes/cast/fixture.rs -o fixture
python3 spikes/cast/probe.py ./fixture
```

Without a fixture argument the Python probe uses FFmpeg-generated inputs for an independent mux-only check. No render is distributed. The tools run offline and temporary files are removed. FFmpeg is an external test dependency.

The Rust fixture writes two stereo pairs. Deck A carries a 997 Hz test signal at the public output. Deck B carries a private 3023 Hz marker at the pre-fader headphone output. The encoder receives both so an incorrect stream selection is detectable.

| Mode | Expected HLS tracks |
| --- | --- |
| Default visualization | One H.264 video track, no audio track |
| Explicit wireless Main Out | One stereo AAC track |
| Picture with wireless Main Out | One H.264 and one stereo AAC track |

Every segment is inspected. Audio checks compare the marker levels on both decoded channels in six interior one-second windows. The private marker must be at least 60 dB below the public marker. A deliberately swapped route must fail. The two-frequency test does not prove complete isolation for all signals. Offline encoding speed is not end-to-end delay.

## Hardware checks before committing to a backend

1. **Audio (#4, #7, #8).** Use an actual four-output interface and two independent stereo devices. Record a loopback of known pulses. Measure cue isolation, p95 beat error during transitions, dropout count and drift over a long set. Disconnect Monitor and confirm there is no fallback to Main.
2. **MIDI (#15–17).** Test a controller with physical faders, jog and LEDs. Verify mapping, reconnect and audio routing independently. The single test CC is an artificial mapping.
3. **Cast (#26, #27).** Use a real receiver and test discovery, live delivery, receiver buffering, A/V offset, explicit audio selection and recovery from network loss. In picture-only mode send no audio. The media probe does not discover devices, implement a Cast sender or use a network.
4. **Platforms.** The ARM checks compile only the device-independent mixer for iOS and Android. Native I/O adapters, mobile packaging and the UI bridge require separate checks. Test an actual packaged desktop app while resizing, minimizing and rendering a second window before selecting the shell.
