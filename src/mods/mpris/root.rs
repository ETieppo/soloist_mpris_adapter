use zbus::interface;

const IDENTITY: &str = "Soloist";
const SUPPORTED_URI_SCHEME: &str = "spotify";

pub struct RootInterface;

#[interface(name = "org.mpris.MediaPlayer2")]
impl RootInterface {
	fn raise(&self) {
	}

	fn quit(&self) {
	}

	#[zbus(property)]
	fn can_quit(&self) -> bool { false }

	#[zbus(property)]
	fn can_raise(&self) -> bool { false }

	#[zbus(property)]
	fn has_track_list(&self) -> bool { false }

	#[zbus(property)]
	fn identity(&self) -> String { IDENTITY.to_owned() }

	#[zbus(property)]
	fn supported_uri_schemes(&self) -> Vec<String> { vec![SUPPORTED_URI_SCHEME.to_owned()] }

	#[zbus(property)]
	fn supported_mime_types(&self) -> Vec<String> { Vec::new() }
}
