mod devices;
use cpal::traits::{DeviceTrait, HostTrait};
use midir::{MidiInput, MidiOutput};
use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("silent") => {
            let ids = args[1..].iter().map(|s| s.parse()).collect::<Result<Vec<usize>, _>>()?;
            return devices::silent(&ids);
        }
        Some("listen") => return devices::listen(args.get(1).ok_or("supply a port")?.parse()?),
        #[cfg(target_os = "macos")]
        Some("loopback") => return devices::loopback(),
        Some(_) => return Err("expected silent, listen or macOS loopback".into()),
        None => (),
    }
    let host = cpal::default_host();
    println!("Audio host: {:?}", host.id());
    let mut count = 0;
    for (i, device) in host.output_devices()?.enumerate() {
        count += 1;
        println!("Audio out {i}: {}", device.name().unwrap_or_default());
        match device.supported_output_configs() {
            Ok(configs) => {
                for c in configs {
                    println!("  {} channels, {}..{} Hz, {:?}", c.channels(),
                             c.min_sample_rate().0, c.max_sample_rate().0, c.sample_format());
                }
            }
            Err(err) => eprintln!("  Could not read capabilities: {err}"),
        }
    }
    println!("Output devices: {count}");
    let input = MidiInput::new("AeonDJ input probe")?;
    let output = MidiOutput::new("AeonDJ output probe")?;
    println!("MIDI inputs: {}, outputs: {}", input.port_count(), output.port_count());
    for (i, port) in input.ports().iter().enumerate() {
        println!("MIDI in {i}: {}", input.port_name(port)?);
    }
    for (i, port) in output.ports().iter().enumerate() {
        println!("MIDI out {i}: {}", output.port_name(port)?);
    }
    Ok(())
}
