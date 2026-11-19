use std::env;
use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::core::AdapterResult;

const SOLOIST_DIRECTORY_NAME: &str = "soloist";
const PORT_FILE_NAME: &str = "ws.port";
const ADDRESS_FILE_NAME: &str = "ws.addr";
const DEFAULT_HOST: &str = "127.0.0.1";

#[derive(Debug, Clone)]
pub struct SoloistEndpointProps {
	pub host: String,
	pub port: u16,
}

impl SoloistEndpointProps {
	pub fn websocket_url(&self) -> String { format!("ws://{}:{}", self.host, self.port) }
}

pub fn resolve_data_directory(explicit_directory: Option<PathBuf>) -> AdapterResult<PathBuf> {
	if let Some(directory) = explicit_directory {
		return Ok(directory);
	}
	if let Some(data_home) = env::var_os("XDG_DATA_HOME") {
		return Ok(PathBuf::from(data_home).join(SOLOIST_DIRECTORY_NAME));
	}
	let home = env::var_os("HOME").ok_or("HOME is not set")?;
	Ok(
		PathBuf::from(home)
			.join(".local")
			.join("share")
			.join(SOLOIST_DIRECTORY_NAME),
	)
}

pub fn read(data_directory: &Path) -> AdapterResult<SoloistEndpointProps> {
	let port = fs::read_to_string(data_directory.join(PORT_FILE_NAME))
		.map_err(|error| format!("Soloist WebSocket API is not running: {error}"))?
		.trim()
		.parse::<u16>()?;
	let host = fs::read_to_string(data_directory.join(ADDRESS_FILE_NAME))
		.map(|address| address.trim().to_owned())
		.ok()
		.filter(|address| !address.is_empty())
		.unwrap_or_else(|| DEFAULT_HOST.to_owned());
	Ok(SoloistEndpointProps { host, port })
}
