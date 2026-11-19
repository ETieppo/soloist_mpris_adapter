use serde::Deserialize;
use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoloistEventEnum {
	AuthState,
	PlaybackState,
	TrackChanged,
	PlaybackChanged,
	VolumeChanged,
	OptionsChanged,
	PositionSync,
	#[serde(other)]
	Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SoloistCommandEnum {
	Play,
	Pause,
	SkipNext,
	SkipPrev,
	Seek,
	SetShuffle,
	SetVolume,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SoloistPlaybackStatusEnum {
	Idle,
	Playing,
	Paused,
	Buffering,
	#[serde(other)]
	Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MprisPlaybackStatusEnum {
	Playing,
	Paused,
	#[default]
	Stopped,
}

impl MprisPlaybackStatusEnum {
	pub fn as_str(self) -> &'static str {
		match self {
			Self::Playing => "Playing",
			Self::Paused => "Paused",
			Self::Stopped => "Stopped",
		}
	}
}

impl From<SoloistPlaybackStatusEnum> for MprisPlaybackStatusEnum {
	fn from(status: SoloistPlaybackStatusEnum) -> Self {
		match status {
			SoloistPlaybackStatusEnum::Playing | SoloistPlaybackStatusEnum::Buffering => Self::Playing,
			SoloistPlaybackStatusEnum::Paused => Self::Paused,
			SoloistPlaybackStatusEnum::Idle | SoloistPlaybackStatusEnum::Unknown => Self::Stopped,
		}
	}
}
