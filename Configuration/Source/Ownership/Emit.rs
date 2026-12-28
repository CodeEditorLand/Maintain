//! # Ownership::Emit: write the ownership map projections
//!
//! ## Contract
//!
//! - `Texts(&Map)`: the three projections keyed by their Land-relative paths
//!   (`Contract::Rust_Projection_Relative`,
//!   `Contract::TypeScript_Projection_Relative`,
//!   `Contract::Map_Artifact_Relative`).
//! - `Fn(Root) -> Result<Vec<String>, String>`: reject blocking build-order
//!   findings first (`Build::Order::Check`), then build the map, render every
//!   projection and write only the files whose bytes differ; return the changed
//!   paths.
//! - `Check(Root) -> Vec<String>`: build and render without writing; return
//!   every missing or stale projection path.
//! - `MUST` create parent directories and never touch `Target`.
//!
//! ## Limits
//!
//! - Writes three projection files; the gate findings are recorded in the map
//!   and enforced by `Check::Fn`, not suppressed by emit.

use std::path::Path;

/// Render every projection keyed by its Land-relative path.
pub fn Texts(
	Map:&super::Model::Map,
) -> Result<Vec<(&'static str, String)>, String> {

	Ok(vec![
		(super::Contract::Rust_Projection_Relative, super::Render::Rust(Map)?),

		(
			super::Contract::TypeScript_Projection_Relative,

			super::Render::TypeScript(Map)?,
		),

		(super::Contract::Map_Artifact_Relative, super::Render::TOML(Map)?),
	])
}

/// Build the map and write every changed projection; return changed paths.
pub fn Fn(Root:&Path) -> Result<Vec<String>, String> {

	crate::Build::Order::Check(Root)?;

	let Map = super::Collect::Build(Root)?;

	let mut Changed:Vec<String> = Vec::new();

	for (Relative, Text) in Texts(&Map)? {
		let At = Root.join(Relative);

		if let Ok(Previous) = std::fs::read_to_string(&At) {
			if Previous == Text {
				continue;
			}
		}

		if let Some(Parent) = At.parent() {
			std::fs::create_dir_all(Parent).map_err(|Why| {
				format!(
					"create ownership projection directory {}: {Why}",

					Parent.display()
				)
			})?;
		}

		std::fs::write(&At, Text.as_bytes()).map_err(|Why| {
			format!("write ownership projection {}: {Why}", At.display())
		})?;

		Changed.push(Relative.to_string());
	}

	Ok(Changed)
}

/// Return every missing or stale ownership projection path without writing.
pub fn Check(Root:&Path) -> Result<Vec<String>, String> {

	let Map = super::Collect::Build(Root)?;

	let mut Stale:Vec<String> = Vec::new();

	for (Relative, Text) in Texts(&Map)? {
		let At = Root.join(Relative);

		match std::fs::read_to_string(&At) {
			Ok(Previous) if Previous == Text => {},

			_ => Stale.push(Relative.to_string()),
		}
	}

	Ok(Stale)
}
