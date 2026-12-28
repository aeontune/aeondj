# ADR 0001 · Keep the mixer independent of the desktop host

**Status** · Proposed for production. Adopted for the experiments.

## Decision

Continue development of the dependency-free Rust mixer and compare CPAL and
midir device adapters on real Windows and Mac hardware. Keep host-specific
windowing, typed IPC and packaging outside the engine. Prefer Tauri for the
first host trial. Run the same workload in Electron before making the shell
decision. Retain the Web Audio baseline for direct comparison and PWA feasibility.

## Evidence

Rust and the Chrome offline fixture both preserved the main mix with private
cue enabled. macOS opened two silent virtual outputs concurrently and
passed a virtual CoreMIDI loopback of 128 ordered messages. Windows hosted CI
had zero audio outputs in the baseline. The media fixture confirmed track
selection and rejected an intentionally wrong route. The Apple dependency
check passed on rerun for the iOS ARM64 target. See the [baseline](../research/audio-midi-cast.md)
and [Apple job](https://github.com/aeontune/aeondj/actions/runs/52109447011/job/161137311987).

## Alternatives and selection gates

Tauri shares Rust tools and a native API boundary. Its platform webview is a
packaging dependency whose availability needs a clean offline Windows test.
Electron bundles Chromium and offers a consistent renderer at an anticipated
size and memory cost. Both can launch the same native engine. The identical
event and media workload needs measured timing and second-window behavior
in both packages. Web Audio has a strong offline signal reference and can
serve a PWA, with channel routing, device access and lifecycle constrained by
browser capabilities.

Use WASAPI/shared mode and Core Audio as initial targets. Evaluate exclusive
mode or ASIO only against a measured Windows routing or timing gap.
Platform-native adapters remain possible if CPAL or midir cannot expose a
required function. Choose a production backend once console devices,
concurrent clocks, hot-plug, cue isolation and controller feedback have been
validated. Choose the production host after issue #30. Keep Cast sender
selection independent of both choices until a live receiver test passes.
