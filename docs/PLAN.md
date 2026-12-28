# AeonDJ delivery plan

[Issue #1](https://github.com/aeontune/aeondj/issues/1) tracks the full roadmap and acceptance criteria.

| Milestone | Work and exit evidence |
| --- | --- |
| Portable hardware baseline | Run the [field diagnostic](https://github.com/aeontune/aeondj/pull/32) on Apple Silicon and Windows x64. Keep console, redirected and virtual results distinct. Record endpoint capabilities, callback activity and MIDI input for #29, #4 and #15. |
| Desktop host decision | Compare Tauri and Electron with the shared probe, then the same active engine and MIDI workload. Verify clean offline launch, timing and second-window behavior before #2 and #3. |
| First playable demo | Implement the shared command model (#5), two local deck sources and an eight-second Mix with manual takeover (#6). Verify private audition on supported routes (#7, #8) and the [physical backend procedure](testing/audio-backend.md). |
| Library and live controls | Add indexing without modifying media, SQLite, search, hidden tracks, queue/Shuffle/Auto Next, cached waveforms, BPM, Sync, offline genre detection, shortcuts and themes. Verify MIDI mappings and LED feedback per device. |
| Audience outputs | Add a separate visualization window and mixed video. Gate wireless picture, Main audio and combined sessions on a physical receiver. |
| Release | Verify portable lifecycle, non-ASCII and read-only routes, long sets, license notices and signed release packages. Publish tested combinations. |

Mobile adapter and app feasibility can proceed in parallel. An installable PWA
is optional at `dj.aeontune.com` if a shared interface and browser mixer make
local two-deck mixing viable. [Desktop and PWA research](research/desktop-hosts.md)
