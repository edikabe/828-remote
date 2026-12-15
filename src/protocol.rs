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
// IDs observed in mute traces for all five LINE OUT pairs.
const LINE_MUTE_IDS: [Option<u8>; 5] = [Some(0), Some(2), Some(4), Some(6), Some(8)];
// Trace order identifies the pair, not physical left/right.
const LINE_TRIM_IDS: [[u8; 2]; 5] = [[12, 8], [1, 3], [5, 7], [6, 4], [2, 0]];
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
    LineMute(OutputSource, u8),
    LineTrim(OutputSource, usize, u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProtocolError {
    UnsupportedMute(OutputSource),
    UnsupportedMono(OutputSource),
}

impl std::fmt::Display for ProtocolError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::UnsupportedMute(source) => {
                write!(formatter, "mute non disponible pour {}", source.label())
            }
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
        ControlAction::SetVolume { source, trim } => {
            let ids = match source {
                OutputSource::Headphones1 => PARAMETER_ID_HEADPHONES_1_TRIM,
                OutputSource::Headphones2 => PARAMETER_ID_HEADPHONES_2_TRIM,
                _ => LINE_TRIM_IDS[source.index() - OutputSource::Line12.index()]
                    .map(|id| [0x13, 0x88, 0, id]),
            };
            Ok(ids.into_iter().map(|id| encode_frame(id, trim)).collect())
        }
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
        ControlAction::SetMute { source, muted } if source.is_line() => {
            let Some(id) = LINE_MUTE_IDS[source.index() - OutputSource::Line12.index()] else {
                return Err(ProtocolError::UnsupportedMute(source));
            };
            Ok(vec![encode_frame([0x04, 0x04, 0, id], u8::from(muted))])
        }
        ControlAction::SetMute { source, .. } => Err(ProtocolError::UnsupportedMute(source)),
        ControlAction::SetMono {
            source: OutputSource::Monitor,
            mono,
        } => Ok(vec![encode_frame(
            PARAMETER_ID_MONITOR_MONO,
            u8::from(mono),
        )]),
        ControlAction::SetMono { source, .. } => Err(ProtocolError::UnsupportedMono(source)),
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
        [0x04, 0x04, 0, id] => LINE_MUTE_IDS.iter().enumerate().find_map(|(i, mute_id)| {
            (*mute_id == Some(id)).then_some(Event::LineMute(
                OutputSource::ALL[OutputSource::Line12.index() + i],
                value,
            ))
        }),
        id if PARAMETER_ID_HEADPHONES_1_TRIM.contains(&id) => Some(Event::Headphones1Trim(value)),
        id if PARAMETER_ID_HEADPHONES_2_TRIM.contains(&id) => Some(Event::Headphones2Trim(value)),
        [0x13, 0x88, 0, channel_id] => LINE_TRIM_IDS.iter().enumerate().find_map(|(i, ids)| {
            let channel = ids.iter().position(|&id| id == channel_id)?;
            let source = OutputSource::ALL[OutputSource::Line12.index() + i];
            Some(Event::LineTrim(source, channel, value))
        }),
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
    fn lines_write_equal_trims_and_decode_channels_separately() {
        for (source, ids) in [
            (OutputSource::Line34, [1, 3]),
            (OutputSource::Line56, [5, 7]),
            (OutputSource::Line78, [6, 4]),
            (OutputSource::Line910, [2, 0]),
            (OutputSource::Line12, [12, 8]),
        ] {
            assert_eq!(
                encode_action(ControlAction::SetVolume { source, trim: 32 }).unwrap(),
                ids.map(|id| vec![0x13, 0x88, 0, id, 0, 1, 32])
            );
            for (channel, id) in ids.into_iter().enumerate() {
                assert_eq!(
                    decode_event(&[0x13, 0x88, 0, id, 33]),
                    Some(Event::LineTrim(source, channel, 33))
                );
            }
            if !source.has_mute_mapping() {
                assert_eq!(
                    encode_action(ControlAction::SetMute {
                        source,
                        muted: true
                    }),
                    Err(ProtocolError::UnsupportedMute(source))
                );
                assert_eq!(
                    encode_action(ControlAction::SetMono { source, mono: true }),
                    Err(ProtocolError::UnsupportedMono(source))
                );
            }
        }
        assert_eq!(decode_event(&[0x13, 0x88, 0, 10, 33]), None);
    }

    #[test]
    fn observed_line_mutes_encode_and_decode_for_all_pairs() {
        for (source, id) in [
            (OutputSource::Line12, 0),
            (OutputSource::Line34, 2),
            (OutputSource::Line56, 4),
            (OutputSource::Line78, 6),
            (OutputSource::Line910, 8),
        ] {
            for value in [1, 0] {
                assert_eq!(
                    decode_event(&[4, 4, 0, id, value]),
                    Some(Event::LineMute(source, value))
                );
                assert_eq!(
                    encode_action(ControlAction::SetMute {
                        source,
                        muted: value == 1
                    })
                    .unwrap(),
                    vec![vec![4, 4, 0, id, 0, 1, value]]
                );
            }
            assert_eq!(
                encode_action(ControlAction::SetMono { source, mono: true }),
                Err(ProtocolError::UnsupportedMono(source))
            );
        }
        assert_eq!(decode_event(&[4, 4, 0, 14, 1]), None);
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
