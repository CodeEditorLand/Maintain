//! # Template::CargoConfig::Compose::Hot_Text: render the hot-crate tables as a TOML fragment

/// Render `Hot` as a TOML fragment without a leading blank line.
pub(in crate::Template::CargoConfig) fn Fn(Hot:&str) -> Result<String, String> {

	if Hot.trim().is_empty() {
		return Ok(String::new());
	}

	let HotDocument = super::Parse::Fn(Hot, "hot crates")?;

	Ok(HotDocument.to_string().trim_start_matches('\n').to_string())
}
