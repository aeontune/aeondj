# AeonDJ contributor instructions

- Communicate with the project owner in Finnish. Write code, UI, documentation,
  commits and GitHub issue updates in English.
- Begin with issue #1, docs/PLAN.md, docs/ARCHITECTURE.md and the applicable
  research and ADR files. Check current refs and CI before repeating an experiment.
- Use feature branches, conventional commits and pull requests. Target the
  experiment branch for follow-up spikes unless a project decision says otherwise.
- Keep the mixer and transport independent of the UI host. Keep Main and private
  Monitor buses independent. Cast visuals start without an audio track and only
  explicit Main Out selection can enable Cast audio.
- Keep local playback offline and original media read-only. Report only fixed
  aliases and bounded measurements in shareable diagnostics.
- Record exact revisions, tested runtime and device combinations, reproduction
  steps and limits. Source review, compile, link, virtual tests and physical tests
  establish different capabilities. Keep hardware claims tied to observed results.
- Retain the AeonDJ MIT license and original attribution. Review third-party terms
  for distributed binaries, media, fonts and other assets. Use AeonTune and the
  Monolith Jukebox as design references for original components.
- Keep one roadmap in issue #1. Link issue evidence to research logs and decision
  records. Keep feature acceptance open while required measurements are pending.
