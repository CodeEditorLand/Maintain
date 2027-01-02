//! # Build::Pipeline::Digest::Normalize_Path: normalize a root-relative changed
//! path for selector matching

pub(crate) fn Fn(Raw: &str) -> String {
	let mut Text = Hosted::Path::Slash::Fn(Raw.trim());

	while let Some(Rest) = Text.strip_prefix("./") {
		Text = Rest.to_string();
	}

	Text.trim_start_matches('/').trim_end_matches('/').to_string()
}
