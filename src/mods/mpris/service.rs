use zbus::Connection;
use zbus::connection::Builder;
use zbus::fdo::RequestNameFlags;
use zbus::fdo::RequestNameReply;

use crate::core::AdapterResult;
use crate::core::soloist::SoloistCommandSender;
use crate::core::state::ChangedPropertiesProps;
use crate::core::state::SharedPlayerStateProps;
use crate::mods::mpris::player::PlayerInterface;
use crate::mods::mpris::root::RootInterface;

const BUS_NAME: &str = "org.mpris.MediaPlayer2.soloist";
const OBJECT_PATH: &str = "/org/mpris/MediaPlayer2";

pub async fn start(
	state: SharedPlayerStateProps,
	commands: SoloistCommandSender,
) -> AdapterResult<Option<Connection>> {
	let connection = Builder::session()
		.serve_at(OBJECT_PATH, RootInterface)
		.serve_at(OBJECT_PATH, PlayerInterface::new(state, commands))
		.build()
		.await?;

	match connection
		.request_name_with_flags(BUS_NAME, RequestNameFlags::DO_NOT_QUEUE)
		.await
	{
		Ok(RequestNameReply::PrimaryOwner | RequestNameReply::AlreadyOwner) => Ok(Some(connection)),
		Ok(_) | Err(zbus::Error::NameTaken) => Ok(None),
		Err(error) => Err(error.into()),
	}
}

pub async fn publish(
	connection: &Connection,
	changed: ChangedPropertiesProps,
	position_microseconds: i64,
) -> AdapterResult<()> {
	let player_ref = connection
		.object_server()
		.interface::<_, PlayerInterface>(OBJECT_PATH)
		.await?;
	let emitter = player_ref.signal_emitter();
	let player = player_ref.get().await;

	if changed.status {
		player.playback_status_changed(emitter).await?;
	}
	if changed.metadata {
		player.metadata_changed(emitter).await?;
	}
	if changed.shuffle {
		player.shuffle_changed(emitter).await?;
	}
	if changed.volume {
		player.volume_changed(emitter).await?;
	}
	drop(player);

	if changed.seeked {
		PlayerInterface::seeked(emitter, position_microseconds).await?;
	}
	Ok(())
}
