# AeonDJ audio, MIDI and Cast research

**27 December 2026 · First experiment · Decision still open**

Keep playback independent of the UI while testing two physical outputs, controller input and a real Cast receiver. Both the Rust mixer and Chrome’s offline audio graph passed their respective private headphone checks. This evidence supports continuing with the native prototype. It does not decide between Electron and Tauri.

| Next question | Where to work | Evidence needed |
| --- | --- | --- |
| Can a tester run the same diagnostic on a Mac and a Windows PC? | [#29 · Codex Cloud handoff](https://github.com/aeontune/aeondj/issues/29) | Standalone probes, shareable reports, clear skipped checks |
| Which desktop host best supports the same engine? | [#30 · Desktop comparison](https://github.com/aeontune/aeondj/issues/30) | Two minimal packaged hosts, matched hardware, timing and packaging results |
| How much of the engine works on mobile? | [#31 · Mobile adapters](https://github.com/aeontune/aeondj/issues/31) | Separate compile, link, launch and real-device results for each OS |

## Measurements

The test code is in [draft PR #28](https://github.com/aeontune/aeondj/pull/28). The native and media tests used [5e63a91](https://github.com/aeontune/aeondj/tree/5e63a91589c0ce68705c14937757d5d56168d78a/spikes) with CPAL 0.16.0 and midir 0.10.3. The [browser reference](https://github.com/aeontune/aeondj/blob/3acdb1d2c3a8e490de8bbc84147f9ecc9c4605e1/experiments/webaudio.cjs) ran separately. Results below refer to those revisions.

| Test and evidence | Observed | What remains unknown |
| --- | --- | --- |
| [Windows x64, WASAPI](https://github.com/aeontune/aeondj/actions/runs/52109157470/job/161127853513) | Four Rust tests passed. The runner exposed zero audio outputs, zero MIDI inputs and one MIDI output. | Physical Windows playback and MIDI input. No output device was available to exercise. |
| [macOS 26, Apple Silicon](https://github.com/aeontune/aeondj/actions/runs/52109157470/job/161127853401) | Four Rust tests passed. Two virtual stereo outputs at 48 kHz float32 processed 384,000 and 384,522 frames during an approximately eight-second observation after warm-up. | Each callback processed mix arithmetic and wrote silence. The 522-frame difference alone cannot establish clock drift, actual delay or analog isolation. |
| [CoreMIDI loopback](https://github.com/aeontune/aeondj/actions/runs/52109157470/job/161127853401) | All 128 CC 16 values arrived in order through a virtual MIDI source. | Controller-specific mappings, jog resolution, LED feedback and reconnect behavior. |
| [Chrome 159 Web Audio](https://github.com/aeontune/aeondj/actions/runs/52109695603/job/161129566519) | Four offline channels at 48 kHz. Across 384,000 frames per channel, changing private cue caused zero difference on Main. Maximum absolute fade error was below 0.00000007. | Real-time output, hardware selection and behavior inside a packaged host. |
| [Cast media preparation](https://github.com/aeontune/aeondj/actions/runs/52109157470/job/161127853155) | All eight picture-only HLS segments omitted audio. Main-only and combined output contained stereo AAC. The highest measured private marker was −128.3 dB relative to the public marker. A deliberately swapped route failed the check as expected. | Discovery, network delivery, receiver compatibility, buffering and sync. The encoder test used two synthetic frequencies and no receiver. |
| [Mobile ARM64 builds](https://github.com/aeontune/aeondj/actions/runs/52109157470/job/161127853155) | The device-independent Rust mixer compiled for iOS and Android. | Linking and running mobile apps, hardware I/O and background audio. Track the [additional Apple check](https://github.com/aeontune/aeondj/actions/runs/52109447011) separately. |

## Run the existing probe

The [tested build artifacts](https://github.com/aeontune/aeondj/actions/runs/52109157470) are unsigned command-line diagnostics. They are temporary CI artifacts, with expiry listed as 3 January 2027. Download the matching archive while available, extract it and open a terminal in the folder containing the executable. If the artifact has expired or the CPU differs, use the [source instructions](https://github.com/aeontune/aeondj/blob/c3fc938c33a44717d7fa53fe0e92faf3fba8a945/docs/native-output-experiment.md). No signing or distribution approval is implied.

### Mac with Apple Silicon

Use the [macOS ARM64 archive](https://github.com/aeontune/aeondj/actions/runs/52109157470/artifacts/17977000179). The first command lists endpoints. The second runs a virtual MIDI test without a controller.

```sh
./aeondj-probe
./aeondj-probe loopback
```

### Windows x64, local or remote

Use the [Windows archive](https://github.com/aeontune/aeondj/actions/runs/52109157470/artifacts/17976286253). In PowerShell, list the devices visible **inside the Windows session**.

```powershell
.\aeondj-probe.exe
```

Record whether the test is at the console, over Remote Desktop, or through another remote control tool. Record where playback is configured to occur. Treat a redirected endpoint such as Remote Audio as a separate test environment. If the session exposes only redirected devices, mark physical routing unverified. When possible, repeat locally or with playback on the Windows host and compare the endpoint lists. Avoid using sound heard over a remote session as an estimate of hardware latency.

### Optional checks on either platform

Replace the example indices with values from the current enumeration. Audio outputs and MIDI inputs use separate lists. Re-enumerate after reconnecting hardware.

| Check | Mac | Windows PowerShell |
| --- | --- | --- |
| Open one output silently | `./aeondj-probe silent 0` | `.\aeondj-probe.exe silent 0` |
| Open two different outputs silently | `./aeondj-probe silent 0 1` | `.\aeondj-probe.exe silent 0 1` |
| Count incoming MIDI messages for ten seconds while moving a fader | `./aeondj-probe listen 0` | `.\aeondj-probe.exe listen 0` |

The silent probe requires float32, 48 kHz and at least two channels per endpoint. Two indices select **two devices**. They do not address channel pairs 1–2 and 3–4 of a single interface. The probe counts messages from a MIDI input without identifying the control or testing its LED. A missing port or an unsupported sample format is a specific limitation to record.

## Field tests still needed

1. **Audio and headphones** ([#4](https://github.com/aeontune/aeondj/issues/4), [#7](https://github.com/aeontune/aeondj/issues/7), [#8](https://github.com/aeontune/aeondj/issues/8)). Use a four-output interface and then two independent stereo devices. Record a loopback of known pulses on Main and a different private signal on Monitor. Repeat eight-second transitions under load. Report p95 beat error against the proposed 20 ms target, dropouts, callback timestamps and drift over a long run. Disconnect Monitor and verify that the cue never reaches Main. These tests require an instrumented playback build beyond the silent probe.
2. **Controllers** ([#15](https://github.com/aeontune/aeondj/issues/15), [#17](https://github.com/aeontune/aeondj/issues/17)). Verify actual fader, jog, Play, Cue, Sync, headphone controls and LED feedback. Reconnect during a mix. Report controller messages separately from the integrated sound card.
3. **Cast** ([#26](https://github.com/aeontune/aeondj/issues/26), [#27](https://github.com/aeontune/aeondj/issues/27)). Start with picture only. Select the receiver explicitly as Main Out for audio-only and combined modes. Measure receiver delay relative to local monitoring, A/V offset and behavior on network loss. Monitor always stays local. Record what the receiver actually played.
4. **Desktop host** ([#30](https://github.com/aeontune/aeondj/issues/30)). Keep the engine, file pair, hardware, sample rate and workload constant when comparing hosts. Exercise resizing, minimizing, second-screen video and offline portable startup.

### Result template

Post one sanitized observation per setup in the relevant issue. Copy verified conclusions into this log when they change a decision. Keep virtual, remote and physical results distinct.

```text
Date / commit / OS / CPU:
Session and playback location:
Device model / driver / firmware / virtual or physical:
Sample rate / format / channels / buffer:
Command or procedure / duration:
Observed values and units:
Outcome (pass, fail, unsupported, unverified):
Relevant issue / evidence link / next check:
```

Remove usernames, hostnames, file paths, serial numbers, IP addresses and private media from any shared evidence.

## Codex Cloud handoff

> Start with issue #29. Read this research log on main and the current draft PR #28. Use a new branch based on the PR head for the diagnostic changes. The test scripts currently target the experiment branch, so configure CI for the new branch or PR. Keep the existing experiments reproducible. Build and verify the reports and CLI on Windows and macOS with synthetic or virtual fixtures. Include a redacted example for a remote session with no physical device. Open a draft PR against the experiment branch, link the run and record what still needs hardware. Keep the production shell decision open for #30.

A cloud run can exercise build and reporting paths. A physical measurement needs the relevant hardware connected to the machine under test.

## Field diagnostic and architecture follow-up

The [field diagnostic draft](https://github.com/aeontune/aeondj/pull/32) extends
the experiment at `c3fc938`. The [workflow](https://github.com/aeontune/aeondj/actions/workflows/aeondj-field-diagnostic.yml)
builds Windows x64 and macOS ARM64 console executables with checksums.
Use `--json` for read-only enumeration or `--guided` for local endpoint
selection, silent callback samples and MIDI counts. The [locked field run](https://github.com/aeontune/aeondj/actions/runs/52224612129) at
`c9069bc` passed mixer and diagnostic tests, release builds, extracted
executable startup and JSON smoke checks on both platforms. It produced
[Windows x64](https://github.com/aeontune/aeondj/actions/runs/52224612129/artifacts/18020654997) and
[macOS ARM64](https://github.com/aeontune/aeondj/actions/runs/52224612129/artifacts/18020558970) artifacts with SHA-256 checksums.
WASAPI exposed zero outputs and one MIDI output. Core Audio exposed virtual
outputs. Neither runner exposed a MIDI input. Compare console and redirected
Windows runs before assigning physical device compatibility.
See the [instructions](https://github.com/aeontune/aeondj/blob/codex/aeondj-field-diagnostic/docs/testing/field-diagnostic.md) and the
[synthetic remote report](../testing/example-remote-report.json).

On [the Apple rerun](https://github.com/aeontune/aeondj/actions/runs/52109447011/job/161137311987),
the iOS ARM64 dependency check passed with the pinned CPAL and midir versions.
macOS 15 also reported 128/128 ordered virtual MIDI messages and 386,048 and
386,752 frames from two virtual outputs over roughly eight seconds.
Physical interface, controller and receiver results remain pending.

The next trials are defined in the [desktop and PWA comparison](desktop-hosts.md),
[mobile adapter research](mobile-adapters.md), [Cast feasibility](google-cast.md)
and [physical audio backend procedure](../testing/audio-backend.md).
