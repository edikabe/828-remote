pub const MAX_OUTPUT_TRIM: u8 = 100;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Direction {
    Louder,
    Quieter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OutputSource {
    Monitor,
    Headphones1,
    Headphones2,
}

impl OutputSource {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Monitor => "MONITOR",
            Self::Headphones1 => "HEADPHONES #1",
            Self::Headphones2 => "HEADPHONES #2",
        }
    }

    pub const fn next(self) -> Self {
        match self {
            Self::Monitor => Self::Headphones1,
            Self::Headphones1 => Self::Headphones2,
            Self::Headphones2 => Self::Monitor,
        }
    }

    pub const fn previous(self) -> Self {
        match self {
            Self::Monitor => Self::Headphones2,
            Self::Headphones1 => Self::Monitor,
            Self::Headphones2 => Self::Headphones1,
        }
    }

    pub const fn supports_mono(self) -> bool {
        matches!(self, Self::Monitor)
    }

    pub const fn has_volume_mapping(self) -> bool {
        matches!(self, Self::Monitor | Self::Headphones1 | Self::Headphones2)
    }

    pub const fn has_mute_mapping(self) -> bool {
        matches!(self, Self::Monitor | Self::Headphones1 | Self::Headphones2)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OutputState {
    pub trim: Option<u8>,
    pub meter: Option<[u8; 2]>,
    pub muted: Option<bool>,
    pub mono: Option<bool>,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ControlState {
    pub monitor: OutputState,
    pub headphones1: OutputState,
    pub headphones2: OutputState,
}

impl ControlState {
    pub const fn output(&self, source: OutputSource) -> &OutputState {
        match source {
            OutputSource::Monitor => &self.monitor,
            OutputSource::Headphones1 => &self.headphones1,
            OutputSource::Headphones2 => &self.headphones2,
        }
    }

    pub fn output_mut(&mut self, source: OutputSource) -> &mut OutputState {
        match source {
            OutputSource::Monitor => &mut self.monitor,
            OutputSource::Headphones1 => &mut self.headphones1,
            OutputSource::Headphones2 => &mut self.headphones2,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlCommand {
    AdjustVolume {
        source: OutputSource,
        direction: Direction,
        step: u8,
    },
    SetMute {
        source: OutputSource,
        muted: bool,
    },
    ToggleMute(OutputSource),
    ToggleMono(OutputSource),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub enum ControlAction {
    SetVolume { source: OutputSource, trim: u8 },
    SetMute { source: OutputSource, muted: bool },
    SetMono { source: OutputSource, mono: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommandError {
    UnknownVolumeState(OutputSource),
    UnknownMuteState(OutputSource),
    UnknownMonoState(OutputSource),
    UnsupportedMono(OutputSource),
}

impl std::fmt::Display for CommandError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let message = match self {
            Self::UnknownVolumeState(source) => {
                format!("volume inconnu pour {}", source.label())
            }
            Self::UnknownMuteState(source) => format!("état mute inconnu pour {}", source.label()),
            Self::UnknownMonoState(source) => {
                format!("état mono inconnu pour {}", source.label())
            }
            Self::UnsupportedMono(source) => {
                format!("commande mono non disponible pour {}", source.label())
            }
        };
        formatter.write_str(&message)
    }
}
impl std::error::Error for CommandError {}

pub trait Command {
    fn apply(&self, state: &mut ControlState) -> Result<Option<ControlAction>, CommandError>;
}

impl Command for ControlCommand {
    fn apply(&self, state: &mut ControlState) -> Result<Option<ControlAction>, CommandError> {
        match *self {
            Self::AdjustVolume {
                source,
                direction,
                step,
            } => {
                let output = state.output_mut(source);
                let trim = output
                    .trim
                    .ok_or(CommandError::UnknownVolumeState(source))?;
                let next = match direction {
                    Direction::Louder => trim.saturating_sub(step),
                    Direction::Quieter => trim.saturating_add(step).min(MAX_OUTPUT_TRIM),
                };
                if next == trim {
                    Ok(None)
                } else {
                    output.trim = Some(next);
                    Ok(Some(ControlAction::SetVolume { source, trim: next }))
                }
            }
            Self::SetMute { source, muted } => {
                state.output_mut(source).muted = Some(muted);
                Ok(Some(ControlAction::SetMute { source, muted }))
            }
            Self::ToggleMute(source) => {
                let output = state.output_mut(source);
                let muted = !output.muted.ok_or(CommandError::UnknownMuteState(source))?;
                output.muted = Some(muted);
                Ok(Some(ControlAction::SetMute { source, muted }))
            }
            Self::ToggleMono(source) => {
                if !source.supports_mono() {
                    return Err(CommandError::UnsupportedMono(source));
                }
                let output = state.output_mut(source);
                let mono = !output.mono.ok_or(CommandError::UnknownMonoState(source))?;
                output.mono = Some(mono);
                Ok(Some(ControlAction::SetMono { source, mono }))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn current_outputs_have_verified_volume_mappings() {
        assert!(OutputSource::Monitor.has_volume_mapping());
        assert!(OutputSource::Headphones1.has_volume_mapping());
        assert!(OutputSource::Headphones2.has_volume_mapping());
    }

    #[test]
    fn volume_is_scoped_to_the_selected_output_and_clamped() {
        let mut state = ControlState {
            monitor: OutputState {
                trim: Some(0),
                ..OutputState::default()
            },
            headphones1: OutputState {
                trim: Some(45),
                ..OutputState::default()
            },
            headphones2: OutputState {
                trim: Some(20),
                ..OutputState::default()
            },
        };

        assert_eq!(
            ControlCommand::AdjustVolume {
                source: OutputSource::Monitor,
                direction: Direction::Louder,
                step: 3,
            }
            .apply(&mut state),
            Ok(None)
        );
        assert_eq!(
            ControlCommand::AdjustVolume {
                source: OutputSource::Headphones1,
                direction: Direction::Quieter,
                step: 5,
            }
            .apply(&mut state),
            Ok(Some(ControlAction::SetVolume {
                source: OutputSource::Headphones1,
                trim: 50,
            }))
        );
        assert_eq!(state.monitor.trim, Some(0));
        assert_eq!(state.headphones1.trim, Some(50));
        assert_eq!(
            ControlCommand::AdjustVolume {
                source: OutputSource::Headphones2,
                direction: Direction::Louder,
                step: 2,
            }
            .apply(&mut state),
            Ok(Some(ControlAction::SetVolume {
                source: OutputSource::Headphones2,
                trim: 18,
            }))
        );
        assert_eq!(state.headphones2.trim, Some(18));
    }

    #[test]
    fn unknown_and_unsupported_controls_do_not_mutate_state() {
        let mut state = ControlState::default();
        let before = state;

        assert_eq!(
            ControlCommand::AdjustVolume {
                source: OutputSource::Headphones1,
                direction: Direction::Louder,
                step: 1,
            }
            .apply(&mut state),
            Err(CommandError::UnknownVolumeState(OutputSource::Headphones1))
        );
        assert_eq!(
            ControlCommand::ToggleMute(OutputSource::Headphones1).apply(&mut state),
            Err(CommandError::UnknownMuteState(OutputSource::Headphones1))
        );
        assert_eq!(
            ControlCommand::ToggleMute(OutputSource::Headphones2).apply(&mut state),
            Err(CommandError::UnknownMuteState(OutputSource::Headphones2))
        );
        assert_eq!(
            ControlCommand::ToggleMono(OutputSource::Headphones1).apply(&mut state),
            Err(CommandError::UnsupportedMono(OutputSource::Headphones1))
        );
        assert_eq!(
            ControlCommand::ToggleMono(OutputSource::Headphones2).apply(&mut state),
            Err(CommandError::UnsupportedMono(OutputSource::Headphones2))
        );
        assert_eq!(
            ControlCommand::ToggleMute(OutputSource::Monitor).apply(&mut state),
            Err(CommandError::UnknownMuteState(OutputSource::Monitor))
        );
        assert_eq!(state, before);
    }

    #[test]
    fn headphones_mute_toggle_changes_only_headphones_state() {
        let mut state = ControlState {
            headphones1: OutputState {
                muted: Some(false),
                ..OutputState::default()
            },
            ..ControlState::default()
        };
        assert_eq!(
            ControlCommand::ToggleMute(OutputSource::Headphones1).apply(&mut state),
            Ok(Some(ControlAction::SetMute {
                source: OutputSource::Headphones1,
                muted: true,
            }))
        );
        assert_eq!(state.headphones1.muted, Some(true));
        assert_eq!(state.monitor.muted, None);
    }

    #[test]
    fn monitor_mono_toggle_changes_only_monitor_state() {
        let mut state = ControlState {
            monitor: OutputState {
                mono: Some(false),
                ..OutputState::default()
            },
            headphones1: OutputState {
                mono: None,
                ..OutputState::default()
            },
            ..ControlState::default()
        };
        assert_eq!(
            ControlCommand::ToggleMono(OutputSource::Monitor).apply(&mut state),
            Ok(Some(ControlAction::SetMono {
                source: OutputSource::Monitor,
                mono: true,
            }))
        );
        assert_eq!(state.monitor.mono, Some(true));
        assert_eq!(state.headphones1.mono, None);
    }
}
