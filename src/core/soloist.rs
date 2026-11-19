use futures_util::SinkExt;
use futures_util::StreamExt;
use futures_util::stream::SplitSink;
use futures_util::stream::SplitStream;
use tokio::net::TcpStream;
use tokio::sync::mpsc::UnboundedSender;
use tokio_tungstenite::MaybeTlsStream;
use tokio_tungstenite::WebSocketStream;
use tokio_tungstenite::tungstenite::Error;
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::tungstenite::error::ProtocolError;

use crate::core::AdapterResult;
use crate::core::dtos::SoloistCommandDto;
use crate::core::dtos::SoloistEventDto;
use crate::core::endpoint::SoloistEndpointProps;

type SoloistSocket = WebSocketStream<MaybeTlsStream<TcpStream>>;

pub type SoloistCommandSender = UnboundedSender<SoloistCommandDto>;

pub struct SoloistEventReader {
	stream: SplitStream<SoloistSocket>,
}

pub struct SoloistCommandWriter {
	sink: SplitSink<SoloistSocket, Message>,
}

pub async fn connect(
	endpoint: &SoloistEndpointProps,
) -> AdapterResult<(SoloistEventReader, SoloistCommandWriter)> {
	let (socket, _) = tokio_tungstenite::connect_async(endpoint.websocket_url()).await?;
	let (sink, stream) = socket.split();
	Ok((SoloistEventReader { stream }, SoloistCommandWriter { sink }))
}

fn is_disconnection(error: &Error) -> bool {
	matches!(
		error,
		Error::ConnectionClosed
			| Error::AlreadyClosed
			| Error::Protocol(ProtocolError::ResetWithoutClosingHandshake)
	)
}

impl SoloistEventReader {
	pub async fn next_event(&mut self) -> AdapterResult<Option<SoloistEventDto>> {
		while let Some(message) = self.stream.next().await {
			let message = match message {
				Ok(message) => message,
				Err(error) if is_disconnection(&error) => return Ok(None),
				Err(error) => return Err(error.into()),
			};
			match message {
				Message::Text(text) => {
					if let Ok(event) = serde_json::from_str::<SoloistEventDto>(text.as_str()) {
						return Ok(Some(event));
					}
				}
				Message::Close(_) => return Ok(None),
				_ => {}
			}
		}
		Ok(None)
	}
}

impl SoloistCommandWriter {
	pub async fn send(&mut self, command: &SoloistCommandDto) -> AdapterResult<()> {
		self
			.sink
			.send(Message::text(serde_json::to_string(command)?))
			.await?;
		Ok(())
	}
}
