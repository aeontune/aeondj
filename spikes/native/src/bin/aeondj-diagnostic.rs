use aeondj_probe::mix;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, SampleRate, StreamError};
use midir::{MidiInput, MidiOutput};
use serde::Serialize;
use std::fmt::Write as _;
use std::io::{self, Write};
use std::path::Path;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

const RATE: u32 = 48_000;
const AUDIO_STEPS: u64 = 32;
const INTERVAL: Duration = Duration::from_millis(250);
const MIDI_DURATION: Duration = Duration::from_secs(10);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Status {
    Available,
    Skipped,
    Missing,
    Unsupported,
    OpenFailed,
    StartFailed,
    DeviceUnavailable,
    StreamError,
    NoActivity,
    Observed,
}

#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Session {
    Local,
    Remote,
    RemoteDesktop,
    #[default]
    Unknown,
}

#[derive(Serialize)]
struct Capability {
    channels: u16,
    min_hz: u32,
    max_hz: u32,
    format: String,
}

#[derive(Serialize)]
struct Endpoint {
    alias: String,
    capabilities_status: Status,
    capabilities: Vec<Capability>,
}

#[derive(Serialize)]
struct Sample {
    elapsed_us: u64,
    latest_callback_us: Option<u64>,
    callbacks: u64,
    frames: u64,
}

#[derive(Serialize)]
struct AudioResult {
    alias: String,
    status: Status,
    channels: Option<u16>,
    rate_hz: u32,
    format: &'static str,
    elapsed_us: u64,
    stream_errors: u64,
    device_unavailable_errors: u64,
    samples: Vec<Sample>,
}

impl AudioResult {
    fn new(index: usize) -> Self {
        Self {
            alias: alias("audio-out", index),
            status: Status::Skipped,
            channels: None,
            rate_hz: RATE,
            format: "F32",
            elapsed_us: 0,
            stream_errors: 0,
            device_unavailable_errors: 0,
            samples: Vec::new(),
        }
    }
}

#[derive(Serialize)]
struct MidiResult {
    alias: Option<String>,
    status: Status,
    elapsed_us: u64,
    messages: u64,
}

#[derive(Serialize)]
struct Report {
    schema_version: u32,
    app_version: &'static str,
    revision: &'static str,
    os: &'static str,
    os_version: Option<String>,
    cpu_arch: &'static str,
    session: Session,
    playback_location: &'static str,
    audio_backend: String,
    audio_inventory: Status,
    audio_outputs: Vec<Endpoint>,
    audio_test: Status,
    audio_results: Vec<AudioResult>,
    midi_input_inventory: Status,
    midi_output_inventory: Status,
    midi_inputs: Vec<String>,
    midi_outputs: Vec<String>,
    midi_test: MidiResult,
}

fn alias(kind: &str, index: usize) -> String {
    format!("{kind}-{}", index + 1)
}

fn inventory(count: usize) -> Status {
    if count == 0 { Status::Missing } else { Status::Available }
}

fn us(duration: Duration) -> u64 {
    duration.as_micros().min(u64::MAX as u128) as u64
}

fn os_version() -> Option<String> {
    let output = if cfg!(target_os = "macos") {
        std::process::Command::new("/usr/bin/sw_vers").arg("-productVersion").output()
    } else if cfg!(target_os = "windows") {
        std::process::Command::new("cmd.exe").args(["/d", "/c", "ver"]).output()
    } else {
        return None;
    }.ok()?;
    if !output.status.success() {
        return None;
    }
    String::from_utf8_lossy(&output.stdout)
        .split(|c: char| !c.is_ascii_digit() && c != '.')
        .find(|token| !token.is_empty() && token.len() <= 32
            && token.split('.').count() >= 2
            && token.split('.').all(|segment| !segment.is_empty()))
        .map(str::to_owned)
}

#[cfg(windows)]
fn windows_remote() -> bool {
    #[link(name = "user32")]
    extern "system" {
        fn GetSystemMetrics(index: i32) -> i32;
    }
    // SM_REMOTESESSION marks a Terminal Services client session.
    unsafe { GetSystemMetrics(0x1000) != 0 }
}

#[cfg(not(windows))]
fn windows_remote() -> bool {
    false
}

fn session_from_choice(choice: &str) -> Session {
    match choice {
        "1" => Session::Local,
        "2" => Session::RemoteDesktop,
        "3" => Session::Remote,
        _ => Session::Unknown,
    }
}

fn prompt(question: &str) -> io::Result<String> {
    print!("{question} ");
    io::stdout().flush()?;
    let mut line = String::new();
    io::stdin().read_line(&mut line)?;
    Ok(line.trim().to_owned())
}

fn selected(line: &str, available: usize, max: usize) -> Option<Vec<usize>> {
    let mut selection = Vec::new();
    for token in line.split_whitespace() {
        let index = token.parse::<usize>().ok()?.checked_sub(1)?;
        if index >= available || selection.len() == max || selection.contains(&index) {
            return None;
        }
        selection.push(index);
    }
    Some(selection)
}

fn choose(question: &str, available: usize, max: usize) -> io::Result<Vec<usize>> {
    if available == 0 {
        return Ok(Vec::new());
    }
    loop {
        if let Some(selection) = selected(&prompt(question)?, available, max) {
            return Ok(selection);
        }
        println!("Select up to {max} distinct listed numbers, or press Enter to skip.");
    }
}

#[derive(Default)]
struct Counters {
    frames: AtomicU64,
    callbacks: AtomicU64,
    latest_callback_us_plus_one: AtomicU64,
    errors: AtomicU64,
    unavailable: AtomicU64,
}

struct RunningOutput {
    stream: cpal::Stream,
    counters: Arc<Counters>,
    result: AudioResult,
}

fn open_output(device: &cpal::Device, mut result: AudioResult, start: Instant, bus: usize)
    -> Result<RunningOutput, AudioResult>
{
    let configs = match device.supported_output_configs() {
        Ok(configs) => configs,
        Err(_) => {
            result.status = Status::DeviceUnavailable;
            return Err(result);
        }
    };
    let config = configs.filter(|config| {
        config.channels() >= 2 && config.sample_format() == SampleFormat::F32
            && config.min_sample_rate().0 <= RATE && config.max_sample_rate().0 >= RATE
    }).min_by_key(|config| config.channels());
    let Some(config) = config else {
        result.status = Status::Unsupported;
        return Err(result);
    };
    let config = config.with_sample_rate(SampleRate(RATE)).config();
    let channels = config.channels as usize;
    result.channels = Some(config.channels);
    let counters = Arc::new(Counters::default());
    let data = Arc::clone(&counters);
    let errors = Arc::clone(&counters);
    let mut cursor = 0;
    let stream = device.build_output_stream(&config, move |buffer: &mut [f32], _| {
        let at = us(start.elapsed());
        let frames = buffer.len() / channels;
        for _ in 0..frames {
            let frame = mix([0.1, -0.1], [0.2, -0.2], cursor as f32 / 384_000.0, true);
            std::hint::black_box(if bus == 0 { frame.main } else { frame.monitor });
            cursor = (cursor + 1) % 384_000;
        }
        buffer.fill(0.0);
        data.frames.fetch_add(frames as u64, Relaxed);
        data.callbacks.fetch_add(1, Relaxed);
        data.latest_callback_us_plus_one.store(at.saturating_add(1), Relaxed);
    }, move |error| {
        errors.errors.fetch_add(1, Relaxed);
        if matches!(error, StreamError::DeviceNotAvailable) {
            errors.unavailable.fetch_add(1, Relaxed);
        }
    }, None);
    match stream {
        Ok(stream) => Ok(RunningOutput { stream, counters, result }),
        Err(error) => {
            result.status = if matches!(error, cpal::BuildStreamError::DeviceNotAvailable) {
                Status::DeviceUnavailable
            } else {
                Status::OpenFailed
            };
            Err(result)
        }
    }
}

fn activity(unavailable: u64, errors: u64, count: u64) -> Status {
    if unavailable > 0 {
        Status::DeviceUnavailable
    } else if errors > 0 {
        Status::StreamError
    } else if count == 0 {
        Status::NoActivity
    } else {
        Status::Observed
    }
}

fn audio_test(devices: &[cpal::Device], selection: &[usize]) -> Vec<AudioResult> {
    let start = Instant::now();
    let mut active = Vec::new();
    let mut results = Vec::new();
    for (bus, &index) in selection.iter().enumerate() {
        let mut result = AudioResult::new(index);
        let Some(device) = devices.get(index) else {
            result.status = Status::Missing;
            results.push((bus, result));
            continue;
        };
        match open_output(device, result, start, bus) {
            Ok(output) => active.push((bus, output)),
            Err(result) => results.push((bus, result)),
        }
    }
    active.retain_mut(|(bus, output)| {
        match output.stream.play() {
            Ok(()) => true,
            Err(error) => {
                let mut result = AudioResult::new(selection[*bus]);
                result.channels = output.result.channels;
                result.status = if matches!(error, cpal::PlayStreamError::DeviceNotAvailable) {
                    Status::DeviceUnavailable
                } else {
                    Status::StartFailed
                };
                results.push((*bus, result));
                false
            }
        }
    });
    let observation = Instant::now();
    if !active.is_empty() {
        println!("Observing silent output callbacks for 8 seconds.");
        for step in 1..=AUDIO_STEPS {
            let deadline = observation + INTERVAL * step as u32;
            thread::sleep(deadline.saturating_duration_since(Instant::now()));
            for (_, output) in &mut active {
                let counters = &output.counters;
                output.result.samples.push(Sample {
                    elapsed_us: us(start.elapsed()),
                    latest_callback_us: counters.latest_callback_us_plus_one.load(Relaxed).checked_sub(1),
                    callbacks: counters.callbacks.load(Relaxed),
                    frames: counters.frames.load(Relaxed),
                });
            }
        }
    }
    for (bus, output) in active {
        let elapsed_us = us(observation.elapsed());
        drop(output.stream);
        let mut result = output.result;
        result.elapsed_us = elapsed_us;
        result.stream_errors = output.counters.errors.load(Relaxed);
        result.device_unavailable_errors = output.counters.unavailable.load(Relaxed);
        result.status = activity(result.device_unavailable_errors, result.stream_errors,
            result.samples.last().map_or(0, |sample| sample.callbacks));
        results.push((bus, result));
    }
    results.sort_by_key(|(bus, _)| *bus);
    results.into_iter().map(|(_, result)| result).collect()
}

fn midi_test(input: MidiInput, ports: &[midir::MidiInputPort], index: usize) -> MidiResult {
    let mut result = MidiResult {
        alias: Some(alias("midi-in", index)), status: Status::Missing, elapsed_us: 0, messages: 0,
    };
    let Some(port) = ports.get(index) else { return result };
    if input.port_name(port).is_err() {
        result.status = Status::DeviceUnavailable;
        return result;
    }
    let count = Arc::new(AtomicU64::new(0));
    let received = Arc::clone(&count);
    let Ok(connection) = input.connect(port, "AeonDJ diagnostic receive", move |_, _, _| {
        received.fetch_add(1, Relaxed);
    }, ()) else {
        result.status = Status::OpenFailed;
        return result;
    };
    println!("Move a hardware control now. Counting MIDI input for 10 seconds.");
    let start = Instant::now();
    thread::sleep(MIDI_DURATION);
    let (input, ()) = connection.close();
    result.elapsed_us = us(start.elapsed());
    result.messages = count.load(Relaxed);
    result.status = activity(u64::from(input.port_name(port).is_err()), 0, result.messages);
    result
}

fn summary(report: &Report) -> String {
    let mut text = format!(
        "AeonDJ hardware diagnostic v{} (schema {})\nRevision {}\n{} {} / {} / {:?} / playback {}\n",
        report.app_version, report.schema_version, report.revision, report.os,
        report.os_version.as_deref().unwrap_or("version unavailable"), report.cpu_arch,
        report.session, report.playback_location,
    );
    let _ = writeln!(text, "Audio backend {}. Outputs {:?}.", report.audio_backend, report.audio_inventory);
    for output in &report.audio_outputs {
        let _ = writeln!(text, "  {} capabilities {:?}", output.alias, output.capabilities_status);
        for cfg in &output.capabilities {
            let _ = writeln!(text, "    {} channels, {}..{} Hz, {}", cfg.channels, cfg.min_hz, cfg.max_hz, cfg.format);
        }
    }
    let _ = writeln!(text, "Silent audio test {:?}", report.audio_test);
    for result in &report.audio_results {
        let (callbacks, frames) = result.samples.last().map_or((0, 0), |sample| (sample.callbacks, sample.frames));
        let _ = writeln!(text, "  {} {:?}, {} Hz {}, {} channels, {} callbacks, {} frames, {} ms, {} errors ({} unavailable)",
            result.alias, result.status, result.rate_hz, result.format, result.channels.unwrap_or(0),
            callbacks, frames, result.elapsed_us / 1000, result.stream_errors, result.device_unavailable_errors);
    }
    let _ = writeln!(text, "MIDI inputs {:?} ({}), outputs {:?} ({}). Input test {} {:?}, {} messages in {} ms.",
        report.midi_input_inventory, report.midi_inputs.len(), report.midi_output_inventory,
        report.midi_outputs.len(), report.midi_test.alias.as_deref().unwrap_or("no selection"),
        report.midi_test.status, report.midi_test.messages, report.midi_test.elapsed_us / 1000);
    text.push_str("Silent callbacks show stream activity. Physical routing, latency, drift and LED feedback require separate measurements.\n");
    text
}

fn collect(guided: bool) -> io::Result<Report> {
    let session = if windows_remote() {
        Session::RemoteDesktop
    } else if guided {
        session_from_choice(&prompt("Session [1 console, 2 Remote Desktop, 3 other remote, Enter unknown]?")?)
    } else {
        Session::Unknown
    };
    let playback_location = if guided && matches!(session, Session::RemoteDesktop | Session::Remote) {
        match prompt("Remote playback setting [1 on host, 2 redirected to client, 3 disabled, Enter unknown]?")?.as_str() {
            "1" => "host",
            "2" => "redirected",
            "3" => "disabled",
            _ => "unknown",
        }
    } else {
        "unknown"
    };
    let host = cpal::default_host();
    let (audio_inventory, devices) = match host.output_devices() {
        Ok(devices) => {
            let list: Vec<_> = devices.collect();
            (inventory(list.len()), list)
        }
        Err(_) => (Status::OpenFailed, Vec::new()),
    };
    let audio_outputs = devices.iter().enumerate().map(|(index, device)| {
        let alias = alias("audio-out", index);
        if guided {
            println!("{} {alias}: {}", index + 1, device.name().unwrap_or_else(|_| "(name unavailable)".into()));
        }
        let (capabilities_status, capabilities) = match device.supported_output_configs() {
            Ok(configs) => {
                let configs: Vec<_> = configs.map(|config| Capability {
                    channels: config.channels(),
                    min_hz: config.min_sample_rate().0,
                    max_hz: config.max_sample_rate().0,
                    format: format!("{:?}", config.sample_format()),
                }).collect();
                (inventory(configs.len()), configs)
            }
            Err(_) => (Status::DeviceUnavailable, Vec::new()),
        };
        Endpoint { alias, capabilities_status, capabilities }
    }).collect();
    let input = MidiInput::new("AeonDJ diagnostic input").ok();
    let inputs = input.as_ref().map(MidiInput::ports).unwrap_or_default();
    let output = MidiOutput::new("AeonDJ diagnostic output").ok();
    let outputs = output.as_ref().map(MidiOutput::ports).unwrap_or_default();
    let midi_input_inventory = input.as_ref().map_or(Status::OpenFailed, |_| inventory(inputs.len()));
    let midi_output_inventory = output.as_ref().map_or(Status::OpenFailed, |_| inventory(outputs.len()));
    if guided {
        if let Some(input) = &input {
            for (index, port) in inputs.iter().enumerate() {
                println!("{} {}: {}", index + 1, alias("midi-in", index),
                    input.port_name(port).unwrap_or_else(|_| "(name unavailable)".into()));
            }
        }
        if let Some(output) = &output {
            for (index, port) in outputs.iter().enumerate() {
                println!("{}: {}", alias("midi-out", index),
                    output.port_name(port).unwrap_or_else(|_| "(name unavailable)".into()));
            }
        }
    }
    let mut audio_results = Vec::new();
    let mut audio_status = if audio_inventory == Status::Available { Status::Skipped } else { audio_inventory };
    let mut midi_result = MidiResult {
        alias: None,
        status: if midi_input_inventory == Status::Available { Status::Skipped } else { midi_input_inventory },
        elapsed_us: 0, messages: 0,
    };
    if guided {
        let selection = choose("Silent audio test [one or two output numbers, Enter skip]?", devices.len(), 2)?;
        if !selection.is_empty() {
            audio_results = audio_test(&devices, &selection);
            audio_status = audio_results.iter().find(|result| result.status != Status::Observed)
                .map_or(Status::Observed, |result| result.status);
        }
        if let Some(input) = input {
            let ports = choose("MIDI input test [one input number, Enter skip]?", inputs.len(), 1)?;
            if let Some(&index) = ports.first() {
                midi_result = midi_test(input, &inputs, index);
            }
        }
    }
    Ok(Report {
        schema_version: 1,
        app_version: env!("CARGO_PKG_VERSION"),
        revision: option_env!("AEONDJ_REVISION").unwrap_or("local-build"),
        os: std::env::consts::OS,
        os_version: os_version(),
        cpu_arch: std::env::consts::ARCH,
        session,
        playback_location,
        audio_backend: format!("{:?}", host.id()),
        audio_inventory,
        audio_outputs,
        audio_test: audio_status,
        audio_results,
        midi_input_inventory,
        midi_output_inventory,
        midi_inputs: (0..inputs.len()).map(|index| alias("midi-in", index)).collect(),
        midi_outputs: (0..outputs.len()).map(|index| alias("midi-out", index)).collect(),
        midi_test: midi_result,
    })
}

fn save(folder: &Path, json: &str, text: &str) -> io::Result<()> {
    std::fs::create_dir(folder)?;
    for (name, content) in [("report.json", json), ("report.txt", text)] {
        let file = std::fs::OpenOptions::new().write(true).create_new(true).open(folder.join(name));
        file.and_then(|mut file| file.write_all(content.as_bytes()))?;
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--help" || flag == "-h" => {
            println!("AeonDJ hardware diagnostic\n  aeondj-diagnostic            Read-only summary\n  aeondj-diagnostic --json     Read-only JSON on stdout\n  aeondj-diagnostic --guided   Pick tests, preview and optionally save");
            return Ok(());
        }
        [] => print!("{}", summary(&collect(false)?)),
        [flag] if flag == "--json" => println!("{}", serde_json::to_string_pretty(&collect(false)?)?),
        [flag] if flag == "--guided" => {
            let report = collect(true)?;
            let json = serde_json::to_string_pretty(&report)? + "\n";
            let text = summary(&report);
            println!("Shareable report preview\n\n{text}\n{json}");
            if prompt("Save report.json and report.txt to a new aeondj-report folder [y/N]?")?
                .eq_ignore_ascii_case("y") {
                save(Path::new("aeondj-report"), &json, &text)?;
                println!("Reports saved locally in aeondj-report.");
            }
        }
        _ => return Err("invalid arguments; use --help".into()),
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_one_and_two_outputs_require_distinct_valid_selections() {
        assert_eq!(inventory(0), Status::Missing);
        assert_eq!(selected("", 0, 2), Some(vec![]));
        assert_eq!(selected("1", 0, 2), None);
        assert_eq!(selected("1", 1, 2), Some(vec![0]));
        assert_eq!(selected("1 2", 1, 2), None);
        assert_eq!(selected("2 1", 2, 2), Some(vec![1, 0]));
        assert_eq!(selected("1 1", 2, 2), None);
    }

    #[test]
    fn midi_and_audio_classify_unavailable_and_disappearing_devices() {
        assert_eq!(selected("1", 0, 1), None);
        assert_eq!(activity(1, 1, 50), Status::DeviceUnavailable);
        assert_eq!(activity(0, 1, 50), Status::StreamError);
        assert_eq!(activity(0, 0, 0), Status::NoActivity);
        assert_eq!(activity(0, 0, 50), Status::Observed);
        assert_eq!(audio_test(&[], &[0])[0].status, Status::Missing);
    }

    #[test]
    fn remote_session_uses_a_fixed_shareable_value() {
        assert_eq!(session_from_choice("1"), Session::Local);
        assert_eq!(session_from_choice("2"), Session::RemoteDesktop);
        assert_eq!(session_from_choice("3"), Session::Remote);
        assert_eq!(session_from_choice("machine.example"), Session::Unknown);
        assert_eq!(serde_json::to_string(&Session::RemoteDesktop).unwrap(), "\"remote_desktop\"");
    }
}
