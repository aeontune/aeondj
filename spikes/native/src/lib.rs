//! A small, device-independent mixer for routing tests. No file decoding or UI.
use std::f32::consts::FRAC_PI_2;

pub type Stereo = [f32; 2];

#[derive(Debug, PartialEq)]
pub struct Frame {
    pub main: Stereo,
    pub monitor: Stereo,
}

/// One test mapping: channel 1, CC 16. Ignore other sources and malformed packets.
pub fn crossfader(bytes: &[u8]) -> Option<f32> {
    match bytes {
        [0xb0, 16, value] if *value <= 127 => Some(*value as f32 / 127.0),
        _ => None,
    }
}

pub fn mix(a: Stereo, b: Stereo, position: f32, pfl_b: bool) -> Frame {
    let (gain_b, gain_a) = match position.clamp(0.0, 1.0) {
        0.0 => (0.0, 1.0),
        1.0 => (1.0, 0.0),
        x => (x * FRAC_PI_2).sin_cos(),
    };
    Frame {
        main: std::array::from_fn(|i| (gain_a * a[i] + gain_b * b[i]) * 0.5),
        monitor: if pfl_b { b } else { [0.0; 2] },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn four_channels_and_private_cue() {
        let a = [0.25, -0.75];
        let b = [-0.5, 0.125];
        let f = mix(a, b, 0.0, true);
        assert_eq!([f.main, f.monitor], [[0.125, -0.375], b]);
        assert_eq!(mix(a, b, 1.0, false).main, [-0.25, 0.0625]);
        assert_eq!(mix([0.0; 2], b, 0.0, true).main, [0.0; 2]);
    }

    #[test]
    fn cc_range_and_rejected_events() {
        assert_eq!(crossfader(&[0xb0, 16, 0]), Some(0.0));
        assert_eq!(crossfader(&[0xb0, 16, 127]), Some(1.0));
        for msg in [&[0xb0, 16][..], &[0xb1,16,1], &[0xb0,16,128], &[0x90,16,1], &[0xb0,17,1]] {
            assert_eq!(crossfader(msg), None);
        }
    }

    #[test]
    fn equal_power_and_pfl_isolation_for_all_cc_values() {
        for value in 0..=127 {
            let x = crossfader(&[0xb0, 16, value]).unwrap();
            let render = |pfl| mix([1.0, 0.0], [0.0, 1.0], x, pfl);
            let [l, r] = render(true).main;
            assert!((l*l + r*r - 0.25).abs() < 1e-6);
            assert_eq!(render(false).main, [l, r]);
            assert_eq!(render(false).monitor, [0.0; 2]);
        }
    }

    #[test]
    fn eight_second_fade_uses_sample_position_not_buffer_size() {
        let end = 8 * 48000;
        let mut previous = 0.0;
        for start in (0..=end).step_by(257) {
            for i in start..(start + 257).min(end + 1) {
                let frame = mix([1.0, 0.0], [0.0, 1.0], i as f32 / end as f32, true);
                assert!(frame.main[1] >= previous && frame.main[1] - previous < 0.000003);
                previous = frame.main[1];
                assert_eq!(frame.monitor, [0.0, 1.0]);
            }
        }
        assert_eq!(previous, 0.5);
    }
}
