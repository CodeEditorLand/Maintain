//! # Template::CargoConfig::Compose::Compose: compose the workspace-root Cargo config document

/// Compose the workspace-root document: parsed head, `Hot` tables, parsed tail.
pub(in crate::Template::CargoConfig) fn Fn(Hot:&str) -> Result<String, String> {

	let HeadDocument = super::Parse::Fn(Head::Const, "CargoConfig/Head.toml")?;

	let TailDocument = super::Parse::Fn(Tail::Const, "CargoConfig/Tail.toml")?;

	let mut Rendered = HeadDocument.to_string();

	let HotText = super::Hot_Text::Fn(Hot)?;

	if !HotText.is_empty() {
		Rendered.push_str(&HotText);

		if !HotText.ends_with("\n\n") {
			Rendered.push('\n');
		}
	}

	Rendered.push_str(&TailDocument.to_string());

	Ok(Rendered)
}

use super::super::Source::{Head, Tail};
