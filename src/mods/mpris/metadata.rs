use std::collections::HashMap;

use zbus::ObjectPath;
use zbus::OwnedVariant;
use zbus::Variant;

use crate::core::state::TrackProps;

const TRACK_PATH_PREFIX: &str = "/org/mpris/MediaPlayer2/track/";
const NO_TRACK_PATH: &str = "/org/mpris/MediaPlayer2/TrackList/NoTrack";
const WEB_URL_PREFIX: &str = "https://open.spotify.com/track/";
const URI_SEPARATOR: char = ':';
const MICROSECONDS_PER_MILLISECOND: i64 = 1000;

fn track_id(track: &TrackProps) -> &str {
	track.uri.rsplit(URI_SEPARATOR).next().unwrap_or_default()
}

pub fn track_object_path(track: Option<&TrackProps>) -> String {
	let Some(track) = track
	else {
		return NO_TRACK_PATH.to_owned();
	};
	let sanitized_id: String = track_id(track)
		.chars()
		.map(|character| {
			if character.is_ascii_alphanumeric() {
				character
			}
			else {
				'_'
			}
		})
		.collect();
	format!("{TRACK_PATH_PREFIX}{sanitized_id}")
}

fn insert(metadata: &mut HashMap<String, OwnedVariant>, key: &str, value: Variant<'_>) {
	if let Ok(owned_value) = OwnedVariant::try_from(value) {
		metadata.insert(key.to_owned(), owned_value);
	}
}

pub fn build(track: Option<&TrackProps>) -> HashMap<String, OwnedVariant> {
	let mut metadata = HashMap::new();
	if let Ok(path) = ObjectPath::try_from(track_object_path(track)) {
		insert(&mut metadata, "mpris:trackid", Variant::from(path));
	}

	let Some(track) = track
	else {
		return metadata;
	};
	insert(
		&mut metadata,
		"mpris:length",
		Variant::from(i64::from(track.duration_ms) * MICROSECONDS_PER_MILLISECOND),
	);
	insert(
		&mut metadata,
		"xesam:title",
		Variant::from(track.title.clone()),
	);
	insert(
		&mut metadata,
		"xesam:artist",
		Variant::from(track.artists.clone()),
	);
	insert(
		&mut metadata,
		"xesam:album",
		Variant::from(track.album.clone()),
	);
	insert(
		&mut metadata,
		"xesam:url",
		Variant::from(format!("{WEB_URL_PREFIX}{}", track_id(track))),
	);
	if let Some(art_url) = &track.art_url {
		insert(
			&mut metadata,
			"mpris:artUrl",
			Variant::from(art_url.clone()),
		);
	}
	metadata
}
