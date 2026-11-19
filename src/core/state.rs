use std::sync::Arc;
use std::sync::Mutex;
use std::time::SystemTime;
use std::time::UNIX_EPOCH;

use crate::core::dtos::EntityDto;
use crate::core::dtos::PositionDto;
use crate::core::dtos::SoloistEventDto;
use crate::core::enums::MprisPlaybackStatusEnum;
use crate::core::enums::SoloistEventEnum;

const PREFERRED_COVER_SIZE: &str = "large";
const MICROSECONDS_PER_MILLISECOND: f64 = 1000.0;
const MAX_VOLUME_PERCENT: f64 = 100.0;

pub type SharedPlayerStateProps = Arc<Mutex<PlayerStateProps>>;

#[derive(Debug, Clone, PartialEq)]
pub struct TrackProps {
	pub uri:         String,
	pub title:       String,
	pub artists:     Vec<String>,
	pub album:       String,
	pub art_url:     Option<String>,
	pub duration_ms: u32,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PositionAnchorProps {
	pub position_ms:  f64,
	pub timestamp_ms: f64,
	pub speed:        f64,
}

#[derive(Debug, Clone, Default)]
pub struct PlayerStateProps {
	pub status:       MprisPlaybackStatusEnum,
	pub track:        Option<TrackProps>,
	pub is_shuffling: bool,
	pub volume:       f64,
	pub position:     Option<PositionAnchorProps>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct ChangedPropertiesProps {
	pub status:   bool,
	pub metadata: bool,
	pub shuffle:  bool,
	pub volume:   bool,
	pub seeked:   bool,
}

fn entity_name(entity: &EntityDto) -> Option<String> {
	entity.decorations.as_ref()?.identity.as_ref()?.name.clone()
}

impl TrackProps {
	pub fn from_entity(entity: &EntityDto) -> Self {
		let decorations = entity.decorations.as_ref();
		let covers = decorations
			.and_then(|decorations| decorations.visual_identity.as_ref())
			.map_or_default(|visual_identity| visual_identity.cover.as_slice());
		let art_url = covers
			.iter()
			.find(|cover| cover.size == PREFERRED_COVER_SIZE)
			.or_else(|| covers.last())
			.map(|cover| cover.url.clone());

		Self {
			uri: entity.uri.clone(),
			title: entity_name(entity).unwrap_or_default(),
			artists: decorations.map_or_default(|decorations| {
				decorations
					.creators
					.iter()
					.filter_map(|creator| entity_name(&creator.entity))
					.collect()
			}),
			album: decorations
				.and_then(|decorations| decorations.parent.as_ref())
				.and_then(|parent| entity_name(&parent.entity))
				.unwrap_or_default(),
			art_url,
			duration_ms: decorations
				.and_then(|decorations| decorations.playback.as_ref())
				.and_then(|playback| playback.duration_ms)
				.and_then(|duration_ms| u32::try_from(duration_ms).ok())
				.unwrap_or_default(),
		}
	}
}

impl From<PositionDto> for PositionAnchorProps {
	fn from(position: PositionDto) -> Self {
		Self {
			position_ms:  position.position_ms,
			timestamp_ms: position.timestamp_ms,
			speed:        position.speed,
		}
	}
}

fn current_time_ms() -> f64 {
	SystemTime::now()
		.duration_since(UNIX_EPOCH)
		.map_or_default(|duration| duration.as_secs_f64() * 1000.0)
}

impl PlayerStateProps {
	pub fn position_ms(&self) -> f64 {
		let Some(anchor) = self.position
		else {
			return 0.0;
		};
		let elapsed_ms = (current_time_ms() - anchor.timestamp_ms).max(0.0);
		let position_ms = anchor.position_ms + elapsed_ms * anchor.speed;
		let duration_ms = f64::from(self.track.as_ref().map_or(0, |track| track.duration_ms));
		if duration_ms > 0.0 {
			position_ms.clamp(0.0, duration_ms)
		}
		else {
			position_ms.max(0.0)
		}
	}

	#[allow(clippy::cast_possible_truncation)]
	pub fn position_microseconds(&self) -> i64 {
		(self.position_ms() * MICROSECONDS_PER_MILLISECOND) as i64
	}

	pub fn apply(&mut self, event: &SoloistEventDto) -> ChangedPropertiesProps {
		let mut changed = ChangedPropertiesProps::default();
		let is_full_snapshot = event.event_type == SoloistEventEnum::PlaybackState;

		if let Some(status) = event.status {
			changed.status = self.replace_status(status.into());
		}
		if is_full_snapshot || event.event_type == SoloistEventEnum::TrackChanged {
			changed.metadata = self.replace_track(event.item.as_ref().map(TrackProps::from_entity));
		}
		if let Some(is_shuffling) = event.options.as_ref().and_then(|options| options.shuffle) {
			changed.shuffle = self.is_shuffling != is_shuffling;
			self.is_shuffling = is_shuffling;
		}
		if let Some(volume) = event.volume {
			let normalized_volume = (volume / MAX_VOLUME_PERCENT).clamp(0.0, 1.0);
			changed.volume = (self.volume - normalized_volume).abs() > f64::EPSILON;
			self.volume = normalized_volume;
		}
		if let Some(position) = event.position {
			self.position = Some(position.into());
			changed.seeked = true;
		}
		changed
	}

	fn replace_status(&mut self, status: MprisPlaybackStatusEnum) -> bool {
		let is_changed = self.status != status;
		self.status = status;
		is_changed
	}

	fn replace_track(&mut self, track: Option<TrackProps>) -> bool {
		let is_changed = self.track != track;
		self.track = track;
		is_changed
	}
}

pub fn lock_state(state: &SharedPlayerStateProps) -> std::sync::MutexGuard<'_, PlayerStateProps> {
	state
		.lock()
		.unwrap_or_else(std::sync::PoisonError::into_inner)
}
