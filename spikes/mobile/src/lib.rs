//! Link probe only. Android calls require a host that initialized ndk-context.

#[cfg(any(target_os = "ios", target_os = "android"))]
#[path = "../../native/src/lib.rs"]
mod mixer;

#[cfg(any(target_os = "ios", target_os = "android"))]
#[no_mangle]
pub extern "C" fn aeondj_mobile_link_probe(midi_index: usize) -> bool {
    use cpal::traits::{DeviceTrait, HostTrait};

    let output_available = cpal::default_host()
        .default_output_device()
        .is_some_and(|device| device.default_output_config().is_ok());

    // Retain the native port-opening path so the linker must resolve AMidi.
    let midi_opened = midir::MidiInput::new("AeonDJ mobile experiment").is_ok_and(|input| {
        input.ports().get(midi_index).is_some_and(|port| {
            input
                .connect(port, "AeonDJ link probe", |_, _, _| {}, ())
                .is_ok()
        })
    });

    let position = mixer::crossfader(&[0xb0, 16, 0]).unwrap_or_default();
    let frame = mixer::mix([0.0; 2], [0.25; 2], position, true);
    output_available && midi_opened && frame.main == [0.0; 2]
}
