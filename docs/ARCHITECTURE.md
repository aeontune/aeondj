# AeonDJ architecture

Status is experimental. The [first ADR](adr/0001-native-engine-boundary.md)
defines the proposed boundary and the production selection gates.

| Layer | Responsibility |
| --- | --- |
| Shared engine | Rust transport, decoded PCM buffering, sample-clock transitions, deck gains, final stereo Main and independent pre-fader Monitor. Process control via bounded queues and publish coarse meter/state snapshots. |
| Native adapters | CPAL/WASAPI and Core Audio first. Discover endpoint capabilities, negotiate formats and channel layouts, and surface route loss. Try ASIO only if the Windows workload needs it and redistribution permits it. Use midir behind an adapter for discovery, timestamped input and explicit feedback. |
| Application | Typed commands for deck, queue, Mix, search and controller actions. React/TypeScript presentation with a narrow bridge. Tauri first challenger and Electron control. |
| Local data | SQLite for indexed metadata, queue-related storage and migrations. Versioned readable JSON for settings. Windows data beside the portable launcher. macOS data in `~/Library/Application Support/AeonDJ/`. Waveforms and analysis are rebuildable caches. |
| Media | Decode and analyze outside the callback. Benchmark bounded PCM under seeking, tempo changes and simultaneous playback. Evaluate media libraries and codec rights against the format matrix in #4 before adopting the production decoder. |
| Audience | One composed public scene feeds the local visualization window and Cast encoder. Use a candidate WebGL visual renderer after licensing review. Cast Main audio can only originate at the final stereo Main tap. |
| Mobile and web | Native mobile lifecycle, file access and device routing via platform adapters. Share UI and commands where feasible. A PWA uses a browser transport and browser capability checks. |

A multichannel interface can use one clock for both stereo pairs. Separate
physical devices require a shared timeline, bounded independent device
buffers, clock estimates and measured drift correction. Mute Monitor on
device loss and require explicit recovery for a lost Main route. Preserve
playback and local cue if the Cast transport fails.

Design original components using AeonTune's palette and Monolith Jukebox
interaction references. Apply separate review to dependency and asset
redistribution, including FFmpeg build flags, codecs, fonts and visual presets.

[Audio, MIDI and Cast baseline](research/audio-midi-cast.md) ·
[Desktop and PWA](research/desktop-hosts.md) ·
[Mobile](research/mobile-adapters.md) ·
[Cast](research/google-cast.md)
