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
    Line12,
    Line34,
    Line56,
    Line78,
    Line910,
}

impl OutputSource {
    pub const ALL: [Self; 8] = [
        Self::Monitor,
        Self::Headphones1,
        Self::Headphones2,
        Self::Line12,
        Self::Line34,
        Self::Line56,
        Self::Line78,
        Self::Line910,
    ];

    pub const fn index(self) -> usize {
        self as usize
    }

    const fn line_index(self) -> Option<usize> {
        self.index().checked_sub(Self::Line12.index())
    }

    pub const fn is_line(self) -> bool {
        self.line_index().is_some()
    }

    pub const fn id(self) -> &'static str {
        match self {
            Self::Monitor => "monitors12",
            Self::Headphones1 => "headphones1",
            Self::Headphones2 => "headphones2",
            Self::Line34 => "line34",
            Self::Line56 => "line56",
            Self::Line78 => "line78",
            Self::Line910 => "line910",
            Self::Line12 => "line12",
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::Monitor => "MONITORING",
            Self::Headphones1 => "PHONES #1",
            Self::Headphones2 => "PHONES #2",
            Self::Line34 => "LINE OUT 3-4",
            Self::Line56 => "LINE OUT 5-6",
            Self::Line78 => "LINE OUT 7-8",
            Self::Line910 => "LINE OUT 9-10",
            Self::Line12 => "LINE OUT 1-2",
        }
    }

    pub const fn next(self) -> Self {
        Self::ALL[(self.index() + 1) % Self::ALL.len()]
    }

    pub const fn previous(self) -> Self {
        Self::ALL[(self.index() + Self::ALL.len() - 1) % Self::ALL.len()]
    }

    pub const fn supports_mono(self) -> bool {
        matches!(self, Self::Monitor)
    }

    pub const fn has_volume_mapping(self) -> bool {
        true
    }

    pub const fn has_mute_mapping(self) -> bool {
        matches!(
            self,
            Self::Monitor | Self::Headphones1 | Self::Headphones2 | Self::Line34
        )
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
    pub line34: OutputState,
    pub line56: OutputState,
    pub line78: OutputState,
    pub line910: OutputState,
    pub line12: OutputState,
    pub(crate) line_channels: [[Option<u8>; 2]; 5],
}

impl ControlState {
    pub fn line_channels(&self, source: OutputSource) -> [Option<u8>; 2] {
        source
            .line_index()
            .map_or([None; 2], |i| self.line_channels[i])
    }

    pub fn observe_line(&mut self, source: OutputSource, channel: usize, value: u8) {
        let Some(i) = source.line_index() else { return };
        let Some(slot) = self.line_channels[i].get_mut(channel) else {
            return;
        };
        *slot = (value <= MAX_OUTPUT_TRIM).then_some(value);
        let [left, right] = self.line_channels[i];
        self.output_mut(source).trim = if left == right { left } else { None };
    }

    pub fn clear_line(&mut self, source: OutputSource) {
        if source.is_line() {
            self.set_trim(source, None);
        }
    }

    fn set_trim(&mut self, source: OutputSource, trim: Option<u8>) {
        self.output_mut(source).trim = trim;
        if let Some(i) = source.line_index() {
            self.line_channels[i] = [trim; 2];
        }
    }

    pub const fn output(&self, source: OutputSource) -> &OutputState {
        match source {
            OutputSource::Monitor => &self.monitor,
            OutputSource::Headphones1 => &self.headphones1,
            OutputSource::Headphones2 => &self.headphones2,
            OutputSource::Line34 => &self.line34,
            OutputSource::Line56 => &self.line56,
            OutputSource::Line78 => &self.line78,
            OutputSource::Line910 => &self.line910,
            OutputSource::Line12 => &self.line12,
        }
    }

    pub fn output_mut(&mut self, source: OutputSource) -> &mut OutputState {
        match source {
            OutputSource::Monitor => &mut self.monitor,
            OutputSource::Headphones1 => &mut self.headphones1,
            OutputSource::Headphones2 => &mut self.headphones2,
            OutputSource::Line34 => &mut self.line34,
            OutputSource::Line56 => &mut self.line56,
            OutputSource::Line78 => &mut self.line78,
            OutputSource::Line910 => &mut self.line910,
            OutputSource::Line12 => &mut self.line12,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControlCommand {
    AlignLine(OutputSource),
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
    SetMono {
        source: OutputSource,
        mono: bool,
    },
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
    UnsupportedMute(OutputSource),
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
            Self::UnsupportedMute(source) => {
                format!("commande mute non disponible pour {}", source.label())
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
            Self::AlignLine(source) => {
                let [Some(left), Some(right)] = state.line_channels(source) else {
                    return Err(CommandError::UnknownVolumeState(source));
                };
                if left == right {
                    return Ok(None);
                }
                // A larger trim is quieter: alignment must never raise either channel.
                let trim = left.max(right);
                state.set_trim(source, Some(trim));
                Ok(Some(ControlAction::SetVolume { source, trim }))
            }
            Self::AdjustVolume {
                source,
                direction,
                step,
            } => {
                let trim = state
                    .output(source)
                    .trim
                    .ok_or(CommandError::UnknownVolumeState(source))?;
                let next = match direction {
                    Direction::Louder => trim.saturating_sub(step),
                    Direction::Quieter => trim.saturating_add(step).min(MAX_OUTPUT_TRIM),
                };
                if next == trim {
                    Ok(None)
                } else {
                    state.set_trim(source, Some(next));
                    Ok(Some(ControlAction::SetVolume { source, trim: next }))
                }
            }
            Self::SetMute { source, .. } | Self::ToggleMute(source)
                if !source.has_mute_mapping() =>
            {
                Err(CommandError::UnsupportedMute(source))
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
            Self::SetMono { source, mono } => {
                if !source.supports_mono() {
                    return Err(CommandError::UnsupportedMono(source));
                }
                state.output_mut(source).mono = Some(mono);
                Ok(Some(ControlAction::SetMono { source, mono }))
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
        assert_eq!(
            OutputSource::ALL.map(OutputSource::id),
            [
                "monitors12",
                "headphones1",
                "headphones2",
                "line12",
                "line34",
                "line56",
                "line78",
                "line910"
            ]
        );
        for (index, source) in OutputSource::ALL.into_iter().enumerate() {
            assert!(source.has_volume_mapping());
            assert_eq!(source.index(), index);
            assert_eq!(source.next().previous(), source);
        }
    }

    #[test]
    fn lines_require_matching_valid_channels_and_adjust_both() {
        for source in OutputSource::ALL.into_iter().filter(|s| s.is_line()) {
            let mut state = ControlState::default();
            let adjust = ControlCommand::AdjustVolume {
                source,
                direction: Direction::Louder,
                step: 2,
            };
            state.observe_line(source, 1, 42);
            assert_eq!(state.line_channels(source), [None, Some(42)]);
            assert_eq!(state.output(source).trim, None);
            state.observe_line(source, 0, 41);
            assert_eq!(
                adjust.apply(&mut state),
                Err(CommandError::UnknownVolumeState(source))
            );
            state.observe_line(source, 0, 42);
            assert_eq!(state.output(source).trim, Some(42));
            assert_eq!(
                adjust.apply(&mut state),
                Ok(Some(ControlAction::SetVolume { source, trim: 40 }))
            );
            assert_eq!(state.line_channels(source), [Some(40); 2]);
            assert_eq!(state.output(source).trim, Some(40));
            state.observe_line(source, 0, 41);
            assert_eq!(state.output(source).trim, None);
            state.observe_line(source, 1, 41);
            assert_eq!(state.output(source).trim, Some(41));
            state.observe_line(source, 0, 101);
            assert_eq!(state.output(source).trim, None);
            assert_eq!(state.line_channels(source), [None, Some(41)]);
        }
    }

    #[test]
    fn alignment_only_lowers_the_louder_channel_of_the_selected_pair() {
        let mut state = ControlState::default();
        for source in OutputSource::ALL {
            let align = ControlCommand::AlignLine(source);
            assert_eq!(
                align.apply(&mut state),
                Err(CommandError::UnknownVolumeState(source))
            );
            if !source.is_line() {
                continue;
            }
            for [a, b] in [[14, 22], [22, 14]] {
                state.observe_line(source, 0, a);
                state.observe_line(source, 1, b);
                assert_eq!(
                    align.apply(&mut state),
                    Ok(Some(ControlAction::SetVolume { source, trim: 22 }))
                );
                assert_eq!(state.output(source).trim, Some(22));
                assert_eq!(state.line_channels(source), [Some(22); 2]);
                assert_eq!(align.apply(&mut state), Ok(None));
            }
        }
        for source in OutputSource::ALL.into_iter().filter(|s| s.is_line()) {
            assert_eq!(state.line_channels(source), [Some(22); 2]);
            state.clear_line(source);
        }
        assert_eq!(state, ControlState::default());
    }

    #[test]
    fn new_lines_reject_mute_and_mono() {
        let mut state = ControlState::default();
        for source in [
            OutputSource::Line56,
            OutputSource::Line78,
            OutputSource::Line910,
        ] {
            assert_eq!(
                ControlCommand::SetMute {
                    source,
                    muted: true
                }
                .apply(&mut state),
                Err(CommandError::UnsupportedMute(source))
            );
            assert_eq!(
                ControlCommand::ToggleMute(source).apply(&mut state),
                Err(CommandError::UnsupportedMute(source))
            );
            assert_eq!(
                ControlCommand::ToggleMono(source).apply(&mut state),
                Err(CommandError::UnsupportedMono(source))
            );
        }
        assert_eq!(state, ControlState::default());
    }

    #[test]
    fn line34_controls_mute_but_not_mono() {
        let source = OutputSource::Line34;
        let mut state = ControlState::default();
        assert_eq!(source.label(), "LINE OUT 3-4");
        assert_eq!(OutputSource::Headphones2.next(), OutputSource::Line12);
        assert_eq!(OutputSource::Monitor.previous(), OutputSource::Line910);
        assert!(source.has_mute_mapping());
        assert_eq!(
            ControlCommand::ToggleMute(source).apply(&mut state),
            Err(CommandError::UnknownMuteState(source))
        );
        assert_eq!(
            ControlCommand::ToggleMono(source).apply(&mut state),
            Err(CommandError::UnsupportedMono(source))
        );
        assert_eq!(state, ControlState::default());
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
            ..ControlState::default()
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
