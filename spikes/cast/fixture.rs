// Feed the real mixer's two stereo buses into the encoding probe. Compile with
// rustc --edition 2021 fixture.rs -o fixture
#[path = "../native/src/lib.rs"]
mod mixer;
use std::io::{BufWriter, Write};

fn main() -> std::io::Result<()> {
    let mut out = BufWriter::new(std::io::stdout().lock());
    let x = mixer::crossfader(&[0xb0, 16, 0]).unwrap();
    for frame in 0..(8 * 48000) {
        let phase = std::f64::consts::TAU * frame as f64 / 48000.0;
        let signal = |hz: f64| [(0.125 * (phase * hz).sin()) as f32; 2];
        let f = mixer::mix(signal(997.0), signal(3023.0), x, true);
        for sample in f.main.into_iter().chain(f.monitor) {
            out.write_all(&sample.to_le_bytes())?;
        }
    }
    out.flush()
}
