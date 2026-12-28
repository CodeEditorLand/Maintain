//! # Release::Note::Short: the first seven characters of one object id

/// The first seven characters of one object id.
pub(crate) fn Fn(Oid:&git2::Oid) -> String {

	let Text = Oid.to_string();

	match Text.get(..7) {
		Some(Short) => Short.to_string(),

		None => Text,
	}
}
