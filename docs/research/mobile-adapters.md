# Mobile feasibility

Scope [#31](https://github.com/aeontune/aeondj/issues/31) covers iOS, iPadOS and Android. Keep the two-deck state machine, mixer sample clock, analysis and library schema shared. Keep audio session lifecycle, device routing, MIDI, file grants and Cast in platform adapters. Use the same typed commands in a touch UI. Mobile can proceed independently from the desktop shell decision and release.

## Evidence by platform

| Stage | iOS and iPadOS | Android |
| --- | --- | --- |
| Mixer compilation | ARM64 compiled on CI without device dependencies | ARM64 compiled on the same CI job without device dependencies |
| Adapter source review | CPAL 0.16.0 selects Core Audio. midir 0.10.3 selects CoreMIDI. CPAL presents one output endpoint on iOS. | CPAL 0.16.0 selects AAudio with API 26 bindings and limits output streams to one or two channels. midir 0.10.3 has no Android backend. midir 0.11.0 adds Android support by linking AMidi, available from API 29. |
| Adapter check and library link | iOS ARM64 adapter check passed. Library linking on device and Apple Silicon simulator targets is tracked separately. | Pending the mobile link workflow on ARM64 using NDK r27d and its API 29 linker |
| App package, link and launch | Pending a signed device development build and an unsigned simulator build | Pending an APK and emulator launch |
| USB audio, MIDI, routing, lifecycle and Cast | Physical iPhone or iPad required | Physical Android device required |

The first Apple dependency attempt was cancelled without a retrievable job log. The [rerun](https://github.com/aeontune/aeondj/actions/runs/52109447011/job/161137311987) passed macOS 15 tests, 128/128 virtual MIDI messages, two concurrent virtual outputs and `cargo check --locked --target aarch64-apple-ios` with CPAL 0.16.0 and midir 0.10.3. The [earlier ARM64 job](https://github.com/aeontune/aeondj/actions/runs/52109157470/job/161127853155) invoked Rust directly on the mixer library.

Versioned sources identify the selected backends and their constraints. [CPAL platform selection](https://github.com/RustAudio/cpal/blob/v0.16.0/src/platform/mod.rs) · [iOS endpoints](https://github.com/RustAudio/cpal/blob/v0.16.0/src/host/coreaudio/ios/enumerate.rs) · [Android stream implementation](https://github.com/RustAudio/cpal/blob/v0.16.0/src/host/aaudio/mod.rs) · [midir 0.10.3 backend selection](https://github.com/Boddlnagg/midir/blob/v0.10.3/src/backend/mod.rs) · [midir 0.11.0 linker configuration](https://github.com/Boddlnagg/midir/blob/v0.11.0/build.rs) · [Android native MIDI](https://developer.android.com/ndk/guides/audio/midi)

## Reproduce the link probes

The [mobile link workflow](https://github.com/aeontune/aeondj/blob/handoff/aeondj-prototypes/.github/workflows/aeondj-mobile-link-probe.yml) checks and links a small library that references the mixer, CPAL and MIDI. The jobs record the toolchain and resolved dependency graph. Each job generates a lockfile and uses it for both check and link. Archive the lockfile with the recorded toolchain when comparing a future run with the first result. The iOS 15 deployment target and Android API 29 linker are probe settings. Product minimums remain open.

On a Mac with Xcode selected, run from the repository root:

```sh
cd spikes/mobile
rustup target add aarch64-apple-ios aarch64-apple-ios-sim
cargo generate-lockfile
export IPHONEOS_DEPLOYMENT_TARGET=15.0
cargo check --locked --target aarch64-apple-ios
cargo build --locked --release --target aarch64-apple-ios
cargo check --locked --target aarch64-apple-ios-sim
cargo build --locked --release --target aarch64-apple-ios-sim
```

On Linux with the Android SDK and NDK r27d installed:

```sh
cd spikes/mobile
rustup target add aarch64-linux-android
cargo generate-lockfile
export CARGO_TARGET_AARCH64_LINUX_ANDROID_LINKER="$ANDROID_HOME/ndk/27.3.13750724/toolchains/llvm/prebuilt/linux-x86_64/bin/aarch64-linux-android29-clang"
cargo check --locked --target aarch64-linux-android
cargo build --locked --release --target aarch64-linux-android
```

Record library compilation, library linking, app packaging, emulator launch and device results separately. The link fixture exports one symbol to retain code from both adapters. It exercises no callback or device. An Android host must initialize the JNI and NDK application context before using the Android adapters. Build the first app probe with one test screen and the same synchronous mixer calls on both platforms. Report actual OS, model, route, port count and lifecycle transitions.

## Platform adapter candidates

**iOS and iPadOS.** Begin with a native audio session coordinator and CPAL for a single output. Query the actual channel layout after session activation. Compare an AVAudioSession/Audio Unit adapter on the same USB device if the CPAL route cannot address or preserve both pairs. Apple documents constrained combinations of physical output devices with the multiroute category. Test a single four-channel USB interface first. Handle interruptions, route changes and media services resets in the native layer. Verify background playback while the app holds an active audio session with the applicable background mode. Start MIDI with pinned midir and CoreMIDI. Test connection notifications, timestamps, USB power, input and LED return. [Audio sessions](https://developer.apple.com/documentation/avfaudio/avaudiosession) · [Multiroute category](https://developer.apple.com/documentation/avfaudio/avaudiosession/category-swift.struct/multiroute) · [Core MIDI](https://developer.apple.com/documentation/coremidi)

**Android.** Begin with CPAL stereo and midir 0.11.0 in the isolated mobile package. Keep desktop versions pinned during the comparison. Prototype Oboe or direct AAudio for four-channel and multi-device routing. Record requested and negotiated performance/sharing modes, sample rate, channel count and route. Oboe can improve version and device adaptation. It cannot guarantee that vendor audio policy exposes the desired route. For Android versions below API 29, compare a Kotlin `MidiManager` bridge with the API 29+ AMidi path if older devices become a product target. Measure the bridge and validate device attach/detach. Verify audio focus, media playback service lifecycle, headset removal and screen lock. [High-performance audio](https://developer.android.com/ndk/guides/audio) · [AAudio](https://developer.android.com/ndk/guides/audio/aaudio/aaudio) · [Background playback](https://developer.android.com/media/media3/session/background-playback)

**Touch and files.** Use the system document picker or folder grant where available. Persist access only when the platform supports it and tolerate revocation or unavailable storage. Keep track metadata and analysis in the app sandbox and original files read-only. Validate touch target size, long press, individual deck controls and adaptation to tablet layout during the app spike. Test suspend and resume during indexing and audio playback. [Apple directory access](https://developer.apple.com/documentation/uikit/view_controllers/providing_access_to_directories) · [Android Storage Access Framework](https://developer.android.com/guide/topics/providers/document-provider)

**Cast.** Prefer Google’s native sender SDKs behind a small Swift/Kotlin bridge for discovery, session state and receiver media controls. iOS requires the applicable local network and Bonjour configuration. Playback must keep working when permission is denied. Implement the same receiver modes as #26 and #27. Start with video-only and no audio track. Enable audio only through explicit Main Out selection, and source it from the final stereo master. Keep private cue outside every Cast payload. Use a physical receiver to measure first-frame delay, audio delay, A/V offset, session loss and recovery. Confirm whether the encoder and sender remain usable under the mobile lifecycle before promising background Cast. [iOS sender setup](https://developers.google.com/cast/docs/ios_sender) · [Android sender setup](https://developers.google.com/cast/docs/android_sender)

## Physical trial

1. Attach a powered class-compliant USB MIDI controller and, separately, a four-channel USB audio interface. Record controller input, LED return and controller-integrated audio as separate observations.
2. Run a synthetic master marker and a distinct private cue marker. Verify each wired output by capture and headphones. Repeat on a separate-device route only after the OS exposes a usable pair. When Monitor disappears, keep it muted. Require explicit recovery for a lost Main route.
3. Exercise route changes, unplug and reconnect, lock, background, foreground, interruption and audio focus loss during a transition. Record the observed frames, dropouts, latency, timing jitter and cue isolation. Treat emulator audio as virtual.
4. Test the three receiver modes with a physical Cast receiver while local cue is active. Verify track presence, latency, sync, local network denial and receiver loss. Record results for each platform and use the desktop test definitions where comparable.

Stereo playback is the initial mobile implementation candidate. Treat four-channel output, two physical outputs, background behavior, controller feedback and Cast as capability gates for each mobile platform. Keep those claims open until a physical trial succeeds.
