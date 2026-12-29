//! # Codegen::Generator::Identity::BuildInfo::Emit: write the build info projections

/// Write the Rust, TypeScript and Markdown projections and splice the Tauri
/// configuration version.
///
/// # Errors
///
/// Returns `Enum::Refused` when the environment cannot be resolved,
/// `Enum::Manifest` when collection, rendering or splicing fails, and
/// `Enum::IO` when a projection cannot be written.
pub fn Fn(
	LandRoot:&Path,

	Identity:&super::super::Typed::Struct,

	DryRun:bool,
) -> Type<bool> {
	let Info = super::Collect::Fn(LandRoot, Identity)?;

	let Producer = super::Constants::Producer::Const;

	let mut Changed = Emit::Write::Bytes::Fn(
		&LandRoot.join(super::Constants::Destination::Rust),
		::Identity::BuildInfo::Render::Rust::Fn(&Info).into_bytes(),
		Producer,
		DryRun,
		None,
	)?
	.Changed;

	Changed |= Emit::Write::Bytes::Fn(
		&LandRoot.join(super::Constants::Destination::TypeScript),
		::Identity::BuildInfo::Render::TypeScript::Fn(&Info).into_bytes(),
		Producer,
		DryRun,
		None,
	)?
	.Changed;

	Changed |= Emit::Write::Bytes::Fn(
		&LandRoot.join(super::Constants::Destination::Docs),
		::Identity::BuildInfo::Render::Docs::Fn(&Info).into_bytes(),
		Producer,
		DryRun,
		None,
	)?
	.Changed;

	Changed |= Write_Tauri(LandRoot, &Info, DryRun)?;

	Ok(Changed)
}

fn Write_Tauri(
	LandRoot:&Path,

	Info:&::Identity::BuildInfo::Struct,

	DryRun:bool,
) -> Type<bool> {
	let At = LandRoot.join(super::Constants::Destination::Tauri);

	let Current = fs::read_to_string(&At)?;

	let Next = Splice_Version(&Current, &Info.Version).ok_or_else(|| {
		Enum::Manifest(format!(
			"BuildInfo: {} has no top-level \"version\" string",
			At.display()
		))
	})?;

	if Next == Current {
		return Ok(false);
	}

	let Emitted = Emit::Write::Bytes::Fn(
		&At,
		Next.into_bytes(),
		super::Constants::Producer::Const,
		DryRun,
		None,
	)?;

	Ok(Emitted.Changed)
}

/// Replace the string value of the last top-level `"version"` member, keeping
/// every other byte of the document (indentation, key order, trailing
/// newline) unchanged. Returns `None` when the document has no `"version"`
/// string.
fn Splice_Version(Text:&str, Version:&str) -> Option<String> {
	if {
		let Eliminated:serde_json::Value = serde_json::from_str(Text).ok()?;

		Eliminated
	}
	.get("version")?
	.as_str()?
		== Version
	{
		return Some(Text.to_string());
	}

	let Key = Text.rfind("\"version\"")?;

	let After = &Text[Key + "\"version\"".len()..];

	let Colon = After.find(':')?;

	let Rest = &After[Colon + 1..];

	let Value_Start =
		Key + "\"version\"".len() + Colon + 1 + Rest.find('"')? + 1;

	let Tail = &Text[Value_Start..];

	let Close = Tail.find('"')?;

	let mut Out = String::with_capacity(Text.len() + Version.len());

	Out.push_str(&Text[..Value_Start]);

	Out.push_str(Version);

	Out.push_str(&Text[Value_Start + Close..]);

	Some(Out)
}

use std::{fs, path::Path};

use ::Generator::Codegen::Engine::Emit;
use ::Generator::Runtime::Error::{Enum, Result::Type};

#[cfg(test)]
mod tests {
	use super::Splice_Version;

	#[test]
	fn splice_replaces_only_the_version_string() {
		assert_eq!(
			Splice_Version(
				"{\n\t\"productName\": \"Mountain\",\n\t\"version\": \"0.0.1\"\n}\n",
				"1.118.0"
			)
			.expect("the document has a version"),
			"{\n\t\"productName\": \"Mountain\",\n\t\"version\": \"1.118.0\"\n}\n"
		);
	}

	#[test]
	fn splice_is_byte_stable_when_the_version_matches() {
		let Before = "{\n\t\"productName\": \"Mountain\",\n\t\"version\": \"1.118.0\"\n}\n";

		assert_eq!(Splice_Version(Before, "1.118.0"), Some(Before.to_string()));
	}

	#[test]
	fn splice_refuses_a_document_without_a_version() {
		assert_eq!(
			Splice_Version(
				"{\n\t\"productName\": \"Mountain\"\n}\n",
				"1.118.0"
			),
			None
		);
	}
}
