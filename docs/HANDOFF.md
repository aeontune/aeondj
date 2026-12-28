# AeonDJ handoff

The production shell and device adapters remain under evaluation. Keep the
existing investigation on [draft #28](https://github.com/aeontune/aeondj/pull/28)
and keep `main` stable.

## Resume in this order

1. **#29 field diagnostic** · Review [draft #32](https://github.com/aeontune/aeondj/pull/32)
   and the [passing locked run](https://github.com/aeontune/aeondj/actions/runs/52224612129) at `c9069bc`.
   Download [Windows x64](https://github.com/aeontune/aeondj/actions/runs/52224612129/artifacts/18020654997) or
   [macOS ARM64](https://github.com/aeontune/aeondj/actions/runs/52224612129/artifacts/18020558970). Both artifacts expire
   on 27 January 2027.
   Run the extracted binary on Apple Silicon and Windows x64, with a second
   Windows run covering console versus Remote Desktop if possible. Request the
   sanitized JSON and text reports from the owner. Check a physical controller
   and an interface with at least four channels when available.
2. **#30 desktop** · The unpublished comparison work is preserved on
   [the prototype handoff branch](https://github.com/aeontune/aeondj/tree/handoff/aeondj-prototypes)
   under `spikes/desktop`. Its first trial compares the same diagnostic
   binary and second-window load in Tauri and Electron. Rebase the prototype
   changes onto the final #32 head before testing. Start a trial branch
   matching `codex/aeondj-*` to exercise package CI. Then implement the
   matched playback and MIDI workload defined in the
   [desktop research](research/desktop-hosts.md) before selecting either shell.
3. **#31 mobile** · The [Apple rerun](https://github.com/aeontune/aeondj/actions/runs/52109447011/job/161137311987)
   passed the iOS ARM64 CPAL/midir dependency check. The prototype handoff
   branch also has an unrun link workflow for device, simulator and Android
   ARM64 libraries. Verify it and then advance to app launch and device testing.
   [Mobile research](research/mobile-adapters.md)
4. **#26 and #27 Cast** · Start with a real receiver, Chrome's supported sender
   and a locally reachable video-only test feed. Then add explicit Main audio,
   combined delivery and receiver-loss testing. Local cue remains private in
   each case. [Cast research](research/google-cast.md)
5. **#4 playable audio** · Follow the [backend procedure](testing/audio-backend.md)
   for timing, hot-plug, cue isolation and format checks. Implement the shared
   command model and two-deck player as described in the [delivery plan](PLAN.md).

For optional `dj.aeontune.com`, reuse the renderer and typed commands if a small
browser adapter can deliver offline local mixing. DNS and deployment remain
open. Publish only after a browser capability and offline restart check.
