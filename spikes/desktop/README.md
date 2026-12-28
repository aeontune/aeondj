# Packaged desktop bridge trial

This fixture uses identical local HTML, CSS and JavaScript for both shells. Both package the same issue #29 executable and invoke only its read-only JSON enumeration. The main view measures request-to-result time, including diagnostic process creation and enumeration. The second view draws the same fixed-size canvas in both hosts. This checks startup, local asset loading, the native bridge and second-window behavior. The issue #30 playback and MIDI timing trial needs a persistent engine, audio I/O and paired physical captures.

## Build locally

Use native Windows x64 or Apple Silicon with Node 24, Rust and platform build tools. From this directory install the pinned direct dependencies and stage the same compiled native executable for both applications. The first install resolves transitive dependencies. Preserve the npm lockfile, both Cargo lockfiles and the reported toolchain before using packages for comparisons. This prototype has no verified package builds or npm/Tauri lockfile yet.

```sh
npm install
npm run stage
npm run electron:pack
```

On Windows use WebView2 already installed for the first Tauri trial. Build its bare executable and place `stage/aeondj-diagnostic.exe` beside it in the test ZIP. Put the entire Electron packaged directory (`dist/win-unpacked`) in a separate ZIP.

```powershell
npm run tauri:build -- --no-bundle
```

On macOS build the Tauri app bundle. Zip each complete app bundle separately, preserving executable mode and application resources.

```sh
npm run tauri:build -- --bundles app
```

The Windows Tauri executable is under `src-tauri/target/release` and the macOS bundle is under `src-tauri/target/release/bundle/macos`. The Electron directory or app bundle is under `dist`. Confirm that the staged helpers have matching checksums and retain the resolved dependency files with the build records.

## Smoke-test the extracted packages

Open each package offline as a standard user. Select **Enumerate audio and MIDI** and verify that both hosts show valid shareable JSON with the same diagnostic revision. Keep both windows open and repeat during resize and minimize/restore. Record readiness, package size, request-to-result time and the test conditions described in the [research procedure](../../docs/research/desktop-hosts.md). Discard driver and device-reconnect effects before comparing host timings. Physical routing, audio callbacks and MIDI performance remain outside this smoke test.

The packaged adapters intentionally expose enumeration and the local second window. They accept no external commands, paths or media from the renderer. The fixture has no dependency on a server during use.

## CI and distribution records

The desktop host trial workflow packages both candidates on each OS, verifies that their bundled diagnostic copies match the staged binary, and collects the archives, checksums and resolved dependency files. It generates lockfiles only where missing and retains them with that run. Use the same resolved lockfiles when reproducing a measurement. Package generation checks binary placement. Open each extracted app to verify the UI and bridge on the target machine.

The archives are unsigned feasibility packages intended for project testing. Original AeonDJ code uses the repository MIT license. Electron bundles Chromium and Node in its runtime and electron-builder preserves Electron's license and Chromium third-party notice files in the packaged app. Tauri's release uses the OS webview. A fixed WebView2 runtime would add Microsoft's separate redistribution terms. The diagnostic uses CPAL (Apache-2.0) and midir (MIT) plus platform-dependent transitive crates. Review the resolved dependencies and collect applicable third-party notices for the app, sidecar and any redistributable runtime before public release. The generated trial icon uses no reference-project assets.
