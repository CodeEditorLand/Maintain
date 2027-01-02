//! # Tools::TauriSurface::Permission::Parse::PermissionReference: parse one vendored Tauri permission `reference.md` for a namespace.
//!
//! ## Contract
//!
//! - `Fn`: Parse one vendored Tauri permission `reference.md` for a namespace.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Parse one vendored Tauri permission `reference.md` for a namespace.
pub fn Fn(
	Text: &str,

	Namespace: &str,
) -> PermissionReference {
	let mut Identifiers = BBTreeSet::new();

	Identifiers.insert(format!("{Namespace}:default"));

	let Backtick = Hosted::Regex::Compile::Fn(r"`([^`\n]+)`")
		.expect("backtick regex is valid");

	for Capture in Backtick.captures_iter(Text) {
		let Identifier = Capture[1].trim();

		if Identifier.starts_with(&format!("{Namespace}:")) {
			Identifiers.insert(Identifier.to_string());
		}
	}

	let DefaultSection = match Text.find("## Permission Table") {
		Some(Index) => &Text[..Index],

		None => Text,
	};

	let Bullet = Hosted::Regex::Compile::Fn(r"(?m)^\s*[-*]\s*`([^`]+)`")
		.expect("bullet regex is valid");

	let mut DefaultIncludes = Vec::new();

	for Capture in Bullet.captures_iter(DefaultSection) {
		let Raw = Capture[1].trim();

		DefaultIncludes.push(match Raw.contains(':') {
			true => Raw.to_string(),

			false => format!("{Namespace}:{Raw}"),
		});
	}

	PermissionReference {
		Namespace: Namespace.to_string(),

		Identifiers,

		DefaultIncludes,
	}
}

use bbtree::unsync::BBTreeSet;

use crate::Tools::TauriSurface::Permission::Row::PermissionReference::Struct as PermissionReference;
