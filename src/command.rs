pub const MIN_MONITOR_TRIM: u8 = 0;
pub const MAX_MONITOR_TRIM: u8 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Louder,
    Quieter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlCommand {
    AdjustMonitor(Direction, u8),
    SetMute(bool),
    ToggleMute,
    ToggleMono,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ControlState {
    pub trim: u8,
    pub muted: Option<bool>,
    pub mono: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlAction {
    SetMonitorTrim(u8),
    SetMute(bool),
    SetMono(bool),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandError {
    UnknownMuteState,
    UnknownMonoState,
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(match self {
            Self::UnknownMuteState => "état mute inconnu",
            Self::UnknownMonoState => "état MONITOR MONO inconnu",
        })
    }
}
impl std::error::Error for CommandError {}

pub trait Command {
    fn apply(&self, state: &mut ControlState) -> Result<Option<ControlAction>, CommandError>;
}

impl Command for ControlCommand {
    fn apply(&self, state: &mut ControlState) -> Result<Option<ControlAction>, CommandError> {
        match *self {
            Self::AdjustMonitor(direction, step) => {
                let next = match direction {
                    Direction::Louder => state.trim.saturating_sub(step).max(MIN_MONITOR_TRIM),
                    Direction::Quieter => state.trim.saturating_add(step).min(MAX_MONITOR_TRIM),
                };
                if next == state.trim {
                    Ok(None)
                } else {
                    state.trim = next;
                    Ok(Some(ControlAction::SetMonitorTrim(next)))
                }
            }
            Self::SetMute(value) => {
                state.muted = Some(value);
                Ok(Some(ControlAction::SetMute(value)))
            }
            Self::ToggleMute => {
                let value = !state.muted.ok_or(CommandError::UnknownMuteState)?;
                state.muted = Some(value);
                Ok(Some(ControlAction::SetMute(value)))
            }
            Self::ToggleMono => {
                let value = !state.mono.ok_or(CommandError::UnknownMonoState)?;
                state.mono = Some(value);
                Ok(Some(ControlAction::SetMono(value)))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commands_clamp_and_refuse_unknown_toggles_without_mutation() {
        let mut state = ControlState {
            trim: 0,
            muted: None,
            mono: None,
        };
        assert_eq!(
            ControlCommand::AdjustMonitor(Direction::Louder, 3).apply(&mut state),
            Ok(None)
        );
        assert_eq!(
            ControlCommand::AdjustMonitor(Direction::Louder, 3).apply(&mut state),
            Ok(None)
        );
        assert_eq!(
            ControlCommand::AdjustMonitor(Direction::Quieter, 200).apply(&mut state),
            Ok(Some(ControlAction::SetMonitorTrim(100)))
        );
        assert_eq!(state.trim, 100);
        assert_eq!(
            ControlCommand::AdjustMonitor(Direction::Quieter, 1).apply(&mut state),
            Ok(None)
        );
        let before = state;
        assert_eq!(
            ControlCommand::ToggleMute.apply(&mut state),
            Err(CommandError::UnknownMuteState)
        );
        assert_eq!(
            ControlCommand::ToggleMono.apply(&mut state),
            Err(CommandError::UnknownMonoState)
        );
        assert_eq!(state, before);
        state.muted = Some(false);
        assert_eq!(
            ControlCommand::ToggleMute.apply(&mut state),
            Ok(Some(ControlAction::SetMute(true)))
        );
        assert_eq!(state.muted, Some(true));
    }
}
