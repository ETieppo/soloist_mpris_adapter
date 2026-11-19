mod core;
mod mods;

use std::env;
use std::path::PathBuf;
use std::process::ExitCode;

use tokio::sync::mpsc;

use crate::core::AdapterResult;
use crate::core::endpoint;
use crate::core::soloist;
use crate::core::state::SharedPlayerStateProps;
use crate::core::state::lock_state;
use crate::mods::mpris::service;

const DATA_DIRECTORY_FLAG: &str = "--data-dir";
const PROGRAM_NAME: &str = "soloist_mpris_adapter";

fn read_data_directory_argument() -> Option<PathBuf> {
	let mut arguments = env::args().skip(1);
	while let Some(argument) = arguments.next() {
		if argument == DATA_DIRECTORY_FLAG {
			return arguments.next().map(PathBuf::from);
		}
	}
	None
}

async fn run() -> AdapterResult<()> {
	let data_directory = endpoint::resolve_data_directory(read_data_directory_argument())?;
	let soloist_endpoint = endpoint::read(&data_directory)?;
	let state = SharedPlayerStateProps::default();
	let (command_sender, mut command_receiver) = mpsc::unbounded_channel();

	let Some(connection) = service::start(state.clone(), command_sender).await?
	else {
		return Ok(());
	};
	let (mut events, mut commands) = soloist::connect(&soloist_endpoint).await?;

	loop {
		tokio::select! {
				event = events.next_event() => {
						let Some(event) = event? else {
								return Ok(());
						};
						let (changed, position) = {
								let mut current_state = lock_state(&state);
								let changed = current_state.apply(&event);
								(changed, current_state.position_microseconds())
						};
						service::publish(&connection, changed, position).await?;
				}
				command = command_receiver.recv() => {
						let Some(command) = command else {
								return Ok(());
						};
						commands.send(&command).await?;
				}
		}
	}
}

#[tokio::main(flavor = "current_thread")]
async fn main() -> ExitCode {
	match run().await {
		Ok(()) => ExitCode::SUCCESS,
		Err(error) => {
			eprintln!("{PROGRAM_NAME}: {error}");
			ExitCode::FAILURE
		}
	}
}
