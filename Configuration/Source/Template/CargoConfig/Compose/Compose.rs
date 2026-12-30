//! # Template::CargoConfig::Compose::Compose: compose the workspace-root Cargo config document

/// Compose the workspace-root document: parsed head and parsed tail.
pub(in crate::Template::CargoConfig) fn Fn() -> Result<String, String> {
	let HeadDocument = super::Parse::Fn(Head::Const, "CargoConfig/Head.toml")?;

	let TailDocument = super::Parse::Fn(Tail::Const, "CargoConfig/Tail.toml")?;

	let mut Rendered = Hosted::Text::Builder::Struct::New();

	Rendered.Text(&HeadDocument.to_string());

	Rendered.Text(&TailDocument.to_string());

	Ok(Rendered.Finish())
}

use super::super::Source::{Head, Tail};
