use serde::Deserialize;
use serde::Serialize;

use crate::core::enums::SoloistCommandEnum;
use crate::core::enums::SoloistEventEnum;
use crate::core::enums::SoloistPlaybackStatusEnum;

const COMMAND_MESSAGE_TYPE: &str = "command";

#[derive(Debug, Deserialize)]
pub struct SoloistEventDto {
	#[serde(rename = "type")]
	pub event_type: SoloistEventEnum,
	pub status:     Option<SoloistPlaybackStatusEnum>,
	pub item:       Option<EntityDto>,
	pub position:   Option<PositionDto>,
	pub volume:     Option<f64>,
	pub options:    Option<OptionsDto>,
}

#[derive(Debug, Deserialize)]
pub struct EntityDto {
	pub uri:         String,
	pub decorations: Option<DecorationsDto>,
}

#[derive(Debug, Deserialize)]
pub struct DecorationsDto {
	pub identity:        Option<IdentityDto>,
	pub visual_identity: Option<VisualIdentityDto>,
	pub parent:          Option<Box<EntityReferenceDto>>,
	#[serde(default)]
	pub creators:        Vec<EntityReferenceDto>,
	pub playback:        Option<EntityPlaybackDto>,
}

#[derive(Debug, Deserialize)]
pub struct EntityReferenceDto {
	pub entity: EntityDto,
}

#[derive(Debug, Deserialize)]
pub struct IdentityDto {
	pub name: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct VisualIdentityDto {
	#[serde(default)]
	pub cover: Vec<CoverDto>,
}

#[derive(Debug, Deserialize)]
pub struct CoverDto {
	pub url:  String,
	pub size: String,
}

#[derive(Debug, Deserialize)]
pub struct EntityPlaybackDto {
	pub duration_ms: Option<u64>,
}

#[derive(Debug, Clone, Copy, Deserialize)]
pub struct PositionDto {
	pub position_ms:  f64,
	pub timestamp_ms: f64,
	pub speed:        f64,
}

#[derive(Debug, Deserialize)]
pub struct OptionsDto {
	pub shuffle: Option<bool>,
}

#[derive(Debug, Serialize)]
pub struct SoloistCommandDto {
	#[serde(rename = "type")]
	message_type: &'static str,
	command:      SoloistCommandEnum,
	#[serde(skip_serializing_if = "Option::is_none")]
	uri:          Option<String>,
	#[serde(skip_serializing_if = "Option::is_none")]
	position_ms:  Option<u64>,
	#[serde(skip_serializing_if = "Option::is_none")]
	enabled:      Option<bool>,
	#[serde(skip_serializing_if = "Option::is_none")]
	volume:       Option<u8>,
}

impl SoloistCommandDto {
	pub fn new(command: SoloistCommandEnum) -> Self {
		Self {
			message_type: COMMAND_MESSAGE_TYPE,
			command,
			uri: None,
			position_ms: None,
			enabled: None,
			volume: None,
		}
	}

	pub fn play_uri(uri: String) -> Self {
		Self {
			uri: Some(uri),
			..Self::new(SoloistCommandEnum::Play)
		}
	}

	pub fn seek(position_ms: u64) -> Self {
		Self {
			position_ms: Some(position_ms),
			..Self::new(SoloistCommandEnum::Seek)
		}
	}

	pub fn set_shuffle(enabled: bool) -> Self {
		Self {
			enabled: Some(enabled),
			..Self::new(SoloistCommandEnum::SetShuffle)
		}
	}

	pub fn set_volume(volume: u8) -> Self {
		Self {
			volume: Some(volume),
			..Self::new(SoloistCommandEnum::SetVolume)
		}
	}
}
