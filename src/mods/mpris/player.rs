use std::collections::HashMap;

use zbus::ObjectPath;
use zbus::OwnedVariant;
use zbus::interface;
use zbus::object_server::SignalEmitter;

use crate::core::dtos::SoloistCommandDto;
use crate::core::enums::MprisPlaybackStatusEnum;
use crate::core::enums::SoloistCommandEnum;
use crate::core::soloist::SoloistCommandSender;
use crate::core::state::PlayerStateProps;
use crate::core::state::SharedPlayerStateProps;
use crate::core::state::lock_state;
use crate::mods::mpris::metadata;

const FIXED_RATE: f64 = 1.0;
const MICROSECONDS_PER_MILLISECOND: i64 = 1000;
const MAX_VOLUME_PERCENT: f64 = 100.0;

pub struct PlayerInterface {
	state:    SharedPlayerStateProps,
	commands: SoloistCommandSender,
}

impl PlayerInterface {
	pub fn new(state: SharedPlayerStateProps, commands: SoloistCommandSender) -> Self {
		Self { state, commands }
	}

	fn send(&self, command: SoloistCommandDto) { let _ = self.commands.send(command); }

	fn read<T>(&self, reader: impl FnOnce(&PlayerStateProps) -> T) -> T {
		reader(&lock_state(&self.state))
	}

	fn seek_to(&self, position_microseconds: i64) {
		let position_ms = (position_microseconds / MICROSECONDS_PER_MILLISECOND).max(0);
		self.send(SoloistCommandDto::seek(position_ms.unsigned_abs()));
	}
}

#[interface(name = "org.mpris.MediaPlayer2.Player")]
impl PlayerInterface {
	fn next(&self) { self.send(SoloistCommandDto::new(SoloistCommandEnum::SkipNext)); }

	fn previous(&self) { self.send(SoloistCommandDto::new(SoloistCommandEnum::SkipPrev)); }

	fn pause(&self) { self.send(SoloistCommandDto::new(SoloistCommandEnum::Pause)); }

	fn play_pause(&self) {
		let is_playing = self.read(|state| state.status == MprisPlaybackStatusEnum::Playing);
		let command = if is_playing {
			SoloistCommandEnum::Pause
		}
		else {
			SoloistCommandEnum::Play
		};
		self.send(SoloistCommandDto::new(command));
	}

	fn stop(&self) { self.send(SoloistCommandDto::new(SoloistCommandEnum::Pause)); }

	fn play(&self) { self.send(SoloistCommandDto::new(SoloistCommandEnum::Play)); }

	fn seek(&self, offset: i64) {
		let position = self.read(PlayerStateProps::position_microseconds);
		self.seek_to(position.saturating_add(offset));
	}

	fn set_position(&self, track_id: ObjectPath<'_>, position: i64) {
		let current_track_path = self.read(|state| metadata::track_object_path(state.track.as_ref()));
		if position >= 0 && track_id.as_str() == current_track_path {
			self.seek_to(position);
		}
	}

	fn open_uri(&self, uri: String) { self.send(SoloistCommandDto::play_uri(uri)); }

	#[zbus(property)]
	fn playback_status(&self) -> String { self.read(|state| state.status.as_str().to_owned()) }

	#[zbus(property)]
	fn rate(&self) -> f64 { FIXED_RATE }

	#[zbus(property)]
	fn set_rate(&mut self, _rate: f64) -> zbus::fdo::Result<()> { Ok(()) }

	#[zbus(property)]
	fn minimum_rate(&self) -> f64 { FIXED_RATE }

	#[zbus(property)]
	fn maximum_rate(&self) -> f64 { FIXED_RATE }

	#[zbus(property)]
	fn shuffle(&self) -> bool { self.read(|state| state.is_shuffling) }

	#[zbus(property)]
	fn set_shuffle(&mut self, is_shuffling: bool) -> zbus::fdo::Result<()> {
		self.send(SoloistCommandDto::set_shuffle(is_shuffling));
		Ok(())
	}

	#[zbus(property)]
	fn metadata(&self) -> HashMap<String, OwnedVariant> {
		self.read(|state| metadata::build(state.track.as_ref()))
	}

	#[zbus(property)]
	fn volume(&self) -> f64 { self.read(|state| state.volume) }

	#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
	#[zbus(property)]
	fn set_volume(&mut self, volume: f64) -> zbus::fdo::Result<()> {
		let percent = (volume.clamp(0.0, 1.0) * MAX_VOLUME_PERCENT).round() as u8;
		self.send(SoloistCommandDto::set_volume(percent));
		Ok(())
	}

	#[zbus(property(emits_changed_signal = "false"))]
	fn position(&self) -> i64 { self.read(PlayerStateProps::position_microseconds) }

	#[zbus(property)]
	fn can_go_next(&self) -> bool { true }

	#[zbus(property)]
	fn can_go_previous(&self) -> bool { true }

	#[zbus(property)]
	fn can_play(&self) -> bool { true }

	#[zbus(property)]
	fn can_pause(&self) -> bool { true }

	#[zbus(property)]
	fn can_seek(&self) -> bool { true }

	#[zbus(property(emits_changed_signal = "const"))]
	fn can_control(&self) -> bool { true }

	#[zbus(signal)]
	pub async fn seeked(emitter: &SignalEmitter<'_>, position: i64) -> zbus::Result<()>;
}
