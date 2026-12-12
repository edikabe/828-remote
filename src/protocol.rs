use crate::command::ControlAction;

pub const PARAMETER_ID_MONITOR_TRIM: [u8; 4] = [0x13, 0x93, 0, 0];
pub const PARAMETER_ID_MONITOR_MONO: [u8; 4] = [0x13, 0x9a, 0, 0];
pub const PARAMETER_ID_MONITOR_MUTE: [u8; 4] = [0x13, 0x9b, 0, 0];
pub const WRITE_FRAME_HEADER: [u8; 2] = [0, 1];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    MonitorTrim(u8),
    MonitorMono(u8),
    MonitorMute(u8),
}

pub fn encode_action(action: ControlAction) -> Vec<u8> {
    let (id, value) = match action {
        ControlAction::SetMonitorTrim(value) => (PARAMETER_ID_MONITOR_TRIM, value),
        ControlAction::SetMono(value) => (PARAMETER_ID_MONITOR_MONO, u8::from(value)),
        ControlAction::SetMute(value) => (PARAMETER_ID_MONITOR_MUTE, u8::from(value)),
    };
    [id.as_slice(), &WRITE_FRAME_HEADER, &[value]].concat()
}

pub fn decode_event(data: &[u8]) -> Option<Event> {
    if data.len() != 5 {
        return None;
    }
    let id: [u8; 4] = data[..4].try_into().ok()?;
    match id {
        PARAMETER_ID_MONITOR_TRIM => Some(Event::MonitorTrim(data[4])),
        PARAMETER_ID_MONITOR_MONO => Some(Event::MonitorMono(data[4])),
        PARAMETER_ID_MONITOR_MUTE => Some(Event::MonitorMute(data[4])),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn encodes_actions_and_decodes_event_frames() {
        assert_eq!(
            encode_action(ControlAction::SetMonitorTrim(42)),
            [0x13, 0x93, 0, 0, 0, 1, 42]
        );
        assert_eq!(
            encode_action(ControlAction::SetMono(true)),
            [0x13, 0x9a, 0, 0, 0, 1, 1]
        );
        assert_eq!(
            encode_action(ControlAction::SetMute(false)),
            [0x13, 0x9b, 0, 0, 0, 1, 0]
        );
        assert_eq!(
            decode_event(&[0x13, 0x9a, 0, 0, 1]),
            Some(Event::MonitorMono(1))
        );
        assert_eq!(
            decode_event(&[0x13, 0x93, 0, 0, 50]),
            Some(Event::MonitorTrim(50))
        );
        assert_eq!(decode_event(&[0; 5]), None);
        assert_eq!(decode_event(&[0x13, 0x9b, 0, 0]), None);
    }
}
