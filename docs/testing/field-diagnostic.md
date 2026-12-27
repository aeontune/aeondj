# AeonDJ field diagnostic

Download the ZIP for Windows x64 or Apple Silicon from the
[field diagnostic Actions workflow](https://github.com/aeontune/aeondj/actions/workflows/aeondj-field-diagnostic.yml).
Extract the entire ZIP into a writable folder and open a terminal there. The
diagnostic is an unsigned experimental command-line executable that uses the
built-in OS audio and MIDI services. Rust and Node.js are build-time tools.

## macOS Terminal

```sh
shasum -a 256 -c SHA256SUMS.txt
chmod +x aeondj-diagnostic
./aeondj-diagnostic
./aeondj-diagnostic --guided
```

If Gatekeeper blocks the binary, verify the artifact origin and checksum before
using the per-app approval in System Settings → Privacy & Security. Intel Macs
need an x86_64 build, which the current workflow does not provide.

## Windows PowerShell

```powershell
Get-FileHash .\aeondj-diagnostic.exe -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
.\aeondj-diagnostic.exe
.\aeondj-diagnostic.exe --guided
```

Compare the two hash values before running. For Remote Desktop, record where
playback is set to occur. Check the labels locally for a redirected output and
repeat at the Windows console or with playback on the host if possible.
Remote listening cannot measure physical output latency. The program detects
Windows Terminal Services when the OS exposes it, and asks about other session
types and playback location in guided mode.

## Run order

1. Run without flags to enumerate anonymously. Run with `--json` for JSON on stdout.
2. Run `--guided` to see the endpoint labels locally. Press Enter to skip any test.
3. Pick one output, then run again with two distinct devices if present. A four-
   channel device is a single endpoint. The probe opens compatible float32
   configurations at 48 kHz and writes silent buffers.
4. Choose a MIDI input and move a fader when prompted. The test only counts
   received messages. It sends no MIDI output and exercises no LED feedback.
5. Review the shareable preview. Confirm to save `aeondj-report/report.json`
   and `aeondj-report/report.txt`. Move the folder before a repeat to avoid
   overwriting results. Share these files manually with issue #29 or #4.

Aliases reset on each run. The report leaves out device names, user and
machine names, paths, network identifiers, serials, MIDI payloads and audio.
JSON contains common-clock callback observations sampled at roughly 250 ms
intervals. Each row gives the elapsed monotonic time, the latest observed
callback time relative to test start, and cumulative frame and callback counts.
Observation time covers about eight seconds after stream start. The buffer
size is chosen by the backend. Treat missing endpoints, configuration
limitations, no activity and device errors as distinct observations.
Physical channel isolation, analog latency and stable drift estimates require
longer loopback tests. A device removal may appear as stalled callbacks or a
backend error, depending on the driver.

## Build from source

Run from `spikes/native`. Use the platform target listed in the workflow.

```sh
cargo +1.93.0 test --locked
cargo +1.93.0 build --locked --release --bin aeondj-diagnostic
```

Set `AEONDJ_REVISION` to the commit SHA when building a field package. The
Windows CI uses a static MSVC C runtime. Builds and smoke tests exercise API
availability and report generation. Use a physical test to establish hardware
behavior.
