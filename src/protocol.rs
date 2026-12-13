use crate::command::{ControlAction, OutputSource};

pub const PARAMETER_ID_MONITOR_TRIM: [u8; 4] = [0x13, 0x93, 0, 0];
pub const PARAMETER_ID_MONITOR_MONO: [u8; 4] = [0x13, 0x9a, 0, 0];
pub const PARAMETER_ID_MONITOR_MUTE: [u8; 4] = [0x13, 0x9b, 0, 0];
pub const PARAMETER_ID_HEADPHONES_1_TRIM: [[u8; 4]; 2] =
    [[0x13, 0x88, 0, 0x0f], [0x13, 0x88, 0, 0x0b]];
pub const PARAMETER_ID_HEADPHONES_1_MUTE: [u8; 4] = [0x04, 0x04, 0, 0x0a];
pub const PARAMETER_ID_HEADPHONES_2_TRIM: [[u8; 4]; 2] =
    [[0x13, 0x88, 0, 0x0d], [0x13, 0x88, 0, 0x09]];
pub const PARAMETER_ID_HEADPHONES_2_MUTE: [u8; 4] = [0x04, 0x04, 0, 0x0c];
pub const WRITE_FRAME_HEADER: [u8; 2] = [0, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeterFrame {
    pub monitor: [u8; 2],
    pub headphones1: [u8; 2],
    pub headphones2: [u8; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    MonitorTrim(u8),
    MonitorMono(u8),
    MonitorMute(u8),
    Headphones1Trim(u8),
    Headphones1Mute(u8),
    Headphones2Trim(u8),
    Headphones2Mute(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    UnsupportedMono(OutputSource),
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedMono(source) => {
                write!(formatter, "mono non disponible pour {}", source.label())
            }
        }
    }
}
impl std::error::Error for ProtocolError {}

fn encode_frame(id: [u8; 4], value: u8) -> Vec<u8> {
    [id.as_slice(), &WRITE_FRAME_HEADER, &[value]].concat()
}

pub fn encode_action(action: ControlAction) -> Result<Vec<Vec<u8>>, ProtocolError> {
    match action {
        ControlAction::SetVolume {
            source: OutputSource::Monitor,
            trim,
        } => Ok(vec![encode_frame(PARAMETER_ID_MONITOR_TRIM, trim)]),
        ControlAction::SetVolume {
            source: OutputSource::Headphones1,
            trim,
        } => Ok(PARAMETER_ID_HEADPHONES_1_TRIM
            .map(|id| encode_frame(id, trim))
            .to_vec()),
        ControlAction::SetVolume {
            source: OutputSource::Headphones2,
            trim,
        } => Ok(PARAMETER_ID_HEADPHONES_2_TRIM
            .map(|id| encode_frame(id, trim))
            .to_vec()),
        ControlAction::SetMute {
            source: OutputSource::Monitor,
            muted,
        } => Ok(vec![encode_frame(
            PARAMETER_ID_MONITOR_MUTE,
            u8::from(muted),
        )]),
        ControlAction::SetMute {
            source: OutputSource::Headphones1,
            muted,
        } => Ok(vec![encode_frame(
            PARAMETER_ID_HEADPHONES_1_MUTE,
            u8::from(muted),
        )]),
        ControlAction::SetMute {
            source: OutputSource::Headphones2,
            muted,
        } => Ok(vec![encode_frame(
            PARAMETER_ID_HEADPHONES_2_MUTE,
            u8::from(muted),
        )]),
        ControlAction::SetMono {
            source: OutputSource::Monitor,
            mono,
        } => Ok(vec![encode_frame(
            PARAMETER_ID_MONITOR_MONO,
            u8::from(mono),
        )]),
        ControlAction::SetMono {
            source: source @ (OutputSource::Headphones1 | OutputSource::Headphones2),
            ..
        } => Err(ProtocolError::UnsupportedMono(source)),
    }
}

pub fn decode_meter_frame(data: &[u8]) -> Option<MeterFrame> {
    if data.len() != 132 || data[..2] != [0x17, 0x70] {
        return None;
    }
    let level = |offset| [data[offset], data[offset + 1]];
    Some(MeterFrame {
        monitor: level(80),
        headphones1: level(90),
        headphones2: level(92),
    })
}

pub fn decode_event(data: &[u8]) -> Option<Event> {
    if data.len() != 5 {
        return None;
    }
    let id: [u8; 4] = data[..4].try_into().ok()?;
    let value = data[4];
    match id {
        PARAMETER_ID_MONITOR_TRIM => Some(Event::MonitorTrim(value)),
        PARAMETER_ID_MONITOR_MONO => Some(Event::MonitorMono(value)),
        PARAMETER_ID_MONITOR_MUTE => Some(Event::MonitorMute(value)),
        PARAMETER_ID_HEADPHONES_1_MUTE => Some(Event::Headphones1Mute(value)),
        PARAMETER_ID_HEADPHONES_2_MUTE => Some(Event::Headphones2Mute(value)),
        id if PARAMETER_ID_HEADPHONES_1_TRIM.contains(&id) => Some(Event::Headphones1Trim(value)),
        id if PARAMETER_ID_HEADPHONES_2_TRIM.contains(&id) => Some(Event::Headphones2Trim(value)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_and_decodes_monitor_actions() {
        assert_eq!(
            encode_action(ControlAction::SetVolume {
                source: OutputSource::Monitor,
                trim: 42,
            })
            .unwrap(),
            vec![vec![0x13, 0x93, 0, 0, 0, 1, 42]]
        );
        assert_eq!(
            encode_action(ControlAction::SetMono {
                source: OutputSource::Monitor,
                mono: true,
            })
            .unwrap(),
            vec![vec![0x13, 0x9a, 0, 0, 0, 1, 1]]
        );
        assert_eq!(
            encode_action(ControlAction::SetMute {
                source: OutputSource::Monitor,
                muted: false,
            })
            .unwrap(),
            vec![vec![0x13, 0x9b, 0, 0, 0, 1, 0]]
        );
        assert_eq!(
            decode_event(&[0x13, 0x9a, 0, 0, 1]),
            Some(Event::MonitorMono(1))
        );
        assert_eq!(
            decode_event(&[0x13, 0x93, 0, 0, 50]),
            Some(Event::MonitorTrim(50))
        );
    }

    #[test]
    fn encodes_verified_headphones_one_volume_and_keeps_mute_and_decode() {
        assert_eq!(
            encode_action(ControlAction::SetVolume {
                source: OutputSource::Headphones1,
                trim: 32,
            })
            .unwrap(),
            vec![
                vec![0x13, 0x88, 0, 0x0f, 0, 1, 32],
                vec![0x13, 0x88, 0, 0x0b, 0, 1, 32],
            ]
        );
        assert_eq!(
            encode_action(ControlAction::SetMute {
                source: OutputSource::Headphones1,
                muted: true,
            })
            .unwrap(),
            vec![vec![0x04, 0x04, 0, 0x0a, 0, 1, 1]]
        );
        assert_eq!(
            decode_event(&[0x13, 0x88, 0, 0x0f, 32]),
            Some(Event::Headphones1Trim(32))
        );
        assert_eq!(
            decode_event(&[0x13, 0x88, 0, 0x0b, 32]),
            Some(Event::Headphones1Trim(32))
        );
        assert_eq!(
            decode_event(&[0x04, 0x04, 0, 0x0a, 1]),
            Some(Event::Headphones1Mute(1))
        );
        assert_eq!(
            encode_action(ControlAction::SetMono {
                source: OutputSource::Headphones1,
                mono: true,
            }),
            Err(ProtocolError::UnsupportedMono(OutputSource::Headphones1))
        );
    }

    #[test]
    fn encodes_verified_headphones_two_volume_and_keeps_mute_and_decode() {
        assert_eq!(
            encode_action(ControlAction::SetVolume {
                source: OutputSource::Headphones2,
                trim: 27,
            })
            .unwrap(),
            vec![
                vec![0x13, 0x88, 0, 0x0d, 0, 1, 27],
                vec![0x13, 0x88, 0, 0x09, 0, 1, 27],
            ]
        );
        assert_eq!(
            encode_action(ControlAction::SetMute {
                source: OutputSource::Headphones2,
                muted: true,
            })
            .unwrap(),
            vec![vec![0x04, 0x04, 0, 0x0c, 0, 1, 1]]
        );
        assert_eq!(
            decode_event(&[0x13, 0x88, 0, 0x0d, 27]),
            Some(Event::Headphones2Trim(27))
        );
        assert_eq!(
            decode_event(&[0x13, 0x88, 0, 0x09, 27]),
            Some(Event::Headphones2Trim(27))
        );
        assert_eq!(
            decode_event(&[0x04, 0x04, 0, 0x0c, 1]),
            Some(Event::Headphones2Mute(1))
        );
        assert_eq!(
            encode_action(ControlAction::SetMono {
                source: OutputSource::Headphones2,
                mono: true,
            }),
            Err(ProtocolError::UnsupportedMono(OutputSource::Headphones2))
        );
    }

    #[test]
    fn decodes_relative_output_levels_from_observed_meter_frame() {
        let mut frame = [0xff; 132];
        frame[..2].copy_from_slice(&[0x17, 0x70]);
        frame[4..6].copy_from_slice(&[70, 71]);
        frame[80..82].copy_from_slice(&[80, 81]);
        frame[90..92].copy_from_slice(&[90, 91]);
        frame[92..94].copy_from_slice(&[92, 93]);

        assert_eq!(
            decode_meter_frame(&frame),
            Some(MeterFrame {
                monitor: [80, 81],
                headphones1: [90, 91],
                headphones2: [92, 93],
            })
        );
    }

    #[test]
    fn preserves_ff_sentinel_for_no_signal_meter_values() {
        let mut frame = [0xff; 132];
        frame[..2].copy_from_slice(&[0x17, 0x70]);
        assert_eq!(
            decode_meter_frame(&frame),
            Some(MeterFrame {
                monitor: [0xff, 0xff],
                headphones1: [0xff, 0xff],
                headphones2: [0xff, 0xff],
            })
        );
        frame[0] = 0;
        assert_eq!(decode_meter_frame(&frame), None);
        assert_eq!(decode_meter_frame(&frame[..131]), None);
    }

    #[test]
    fn rejects_malformed_and_unmapped_events() {
        assert_eq!(decode_event(&[0; 5]), None);
        assert_eq!(decode_event(&[0x13, 0x9b, 0, 0]), None);
    }
}
