use aeondj_probe::mix;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SampleRate};
use midir::MidiInput;
use std::error::Error;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};
use std::sync::Arc;
use std::time::Duration;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Open one or two real devices. Render the mixer in each callback, but send
// silence to the device. Never start sound just because a probe was launched.
pub fn silent(indices: &[usize]) -> Result<()> {
    if indices.is_empty() || indices.len() > 2 || (indices.len() == 2 && indices[0] == indices[1]) {
        return Err("select one or two distinct device indices".into());
    }
    let devices: Vec<_> = cpal::default_host().output_devices()?.collect();
    let mut streams = vec![];
    let failures = Arc::new(AtomicUsize::new(0));
    for (bus, &index) in indices.iter().enumerate() {
        let device = devices.get(index).ok_or("missing output")?;
        let cfg = device.supported_output_configs()?.find(|s|
            s.channels() >= 2 && s.sample_format() == SampleFormat::F32
            && s.min_sample_rate().0 <= 48000 && s.max_sample_rate().0 >= 48000
        ).ok_or("requires f32 and at least two channels at 48 kHz")?
            .with_sample_rate(SampleRate(48000)).config();
        let channels = cfg.channels() as usize;
        let frames = Arc::new(AtomicUsize::new(0));
        let count = frames.clone();
        let err = failures.clone();
        let mut cursor = 0usize;
        let stream = device.build_output_stream(&cfg, move |out: &mut [f32], _| {
            let n = out.len() / channels;
            for _ in 0..n {
                let frame = mix([0.1, -0.1], [0.2, -0.2], (cursor % 384000) as f32 / 384000.0, true);
                std::hint::black_box(if bus == 0 { frame.main } else { frame.monitor });
                cursor += 1;
            }
            out.fill(0.0);
            count.fetch_add(n, Relaxed);
        }, move |_| { err.fetch_add(1, Relaxed); }, None)?;
        streams.push((stream, frames));
    }
    for (stream, _) in &streams { stream.play()?; }
    std::thread::sleep(Duration::from_secs(1));
    let before: Vec<_> = streams.iter().map(|(_, f)| f.load(Relaxed)).collect();
    std::thread::sleep(Duration::from_secs(8));
    for (i, (_, f)) in streams.iter().enumerate() {
        let delta = f.load(Relaxed) - before[i];
        println!("bus {i}: {delta} frames in ~8 s");
        if delta < 336000 || delta > 432000 { return Err("unexpected frame count".into()); }
    }
    if failures.load(Relaxed) != 0 { return Err("stream error".into()); }
    Ok(())
}

pub fn listen(index: usize) -> Result<()> {
    let input = MidiInput::new("AeonDJ listen")?;
    let ports = input.ports();
    let count = Arc::new(AtomicUsize::new(0));
    let tally = count.clone();
    let connection = input.connect(ports.get(index).ok_or("missing input")?, "AeonDJ receive",
        move |_, _, _| { tally.fetch_add(1, Relaxed); }, ())?;
    println!("Move a controller for 10 s. No payloads are logged or sent.");
    std::thread::sleep(Duration::from_secs(10));
    drop(connection);
    let n = count.load(Relaxed);
    println!("Input messages: {n}");
    if n == 0 { return Err("no MIDI input observed".into()); }
    Ok(())
}

#[cfg(target_os = "macos")]
pub fn loopback() -> Result<()> {
    use midir::{MidiOutput, os::unix::VirtualOutput};
    use std::{sync::mpsc, thread};
    let name = format!("AeonDJ-loop-{}", std::process::id());
    let mut output = MidiOutput::new("AeonDJ TX")?.create_virtual(&name)?;
    let input = MidiInput::new("AeonDJ RX")?;
    let port = (0..30).find_map(|_| {
        thread::sleep(Duration::from_millis(100));
        input.ports().into_iter().find(|p| input.port_name(p).is_ok_and(|s| s.contains(&name)))
    }).ok_or("virtual MIDI source missing")?;
    let (tx, rx) = mpsc::sync_channel(256);
    let _connection = input.connect(&port, "loop", move |_, msg, _| {
        if let Some(value) = aeondj_probe::crossfader(msg) { let _ = tx.try_send(value); }
    }, ())?;
    thread::sleep(Duration::from_millis(100));
    for n in 0..=127 {
        output.send(&[0xb0,16,n])?;
        thread::sleep(Duration::from_millis(2));
    }
    for n in 0..=127 {
        let value = rx.recv_timeout(Duration::from_secs(1))?;
        if value != n as f32 / 127.0 { return Err("MIDI order or value mismatch".into()); }
    }
    println!("CoreMIDI loopback: 128/128 ordered fader CCs");
    Ok(())
}
