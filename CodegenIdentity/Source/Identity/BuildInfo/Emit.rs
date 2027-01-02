//! # CodegenIdentity::Identity::BuildInfo::Emit: write the build info projections
//!
//! ## Contract
//!
//! - The three independent projections probe/render misses through
//!   `Output::Batch::Bytes` (bounded parallel misses, ordered writes) and the
//!   single Tauri version splice stays on `Emit::Skip::Fn`, all with the
//!   canonical build-info material, renderer identity and producer before
//!   rendering; a hit whose existing output still has its recorded SHA-256
//!   skips rendering and writing, and a miss writes through the one write stage
//!   and records the pre-render marker on a real run.
//!
//! ## Classification
//!
//! - The TypeScript `BuildInfo.ts` projection is a typed value-atom projection,
//!   not a Container row table: `BuildInfo` is the one build metadata record
//!   derived from `product.json` and the resolved build environment through
//!   `::Identity::BuildInfo::Collect`, and `BuildInfoTelemetryAttributes` is
//!   the derived four-entry key/value list over the same record. The Rust
//!   record is already a Container subject
//!   (`::Identity::BuildInfo::Model::BuildInfoKind`); the TypeScript form keeps
//!   plain values so consumers read `BuildInfo.Version` and iterate the
//!   attribute list without per-entry identity, status or facets. The
//!   TypeScript renderer itself is owned by
//!   `::Identity::BuildInfo::Render::TypeScript` (manual string emission; see
//!   the derivation follow-up); this module owns the jobs, paths and Tauri
//!   version splice.

/// Write the Rust, TypeScript and Markdown projections and splice the Tauri
/// configuration version.
///
/// # Errors
///
/// Returns `Enum::Refused` when the environment cannot be resolved,
/// `Enum::Manifest` when collection, rendering or splicing fails, and
/// `Enum::IO` when a projection cannot be written.
pub fn Fn(
	LandRoot: &Path,

	Identity: &super::super::Typed::IdentityTyped,

	DryRun: bool,
) -> ErrorResultType<bool> {
	let Info = super::Collect::Fn(LandRoot, Identity)?;

	let Producer = super::Constants::Producer::Const;

	let Material =
		Emit::Skip::Digest_Rows("build-info", std::slice::from_ref(&Info));

	let mut Changed = ::CodegenOutput::Output::Batch::Bytes(
		LandRoot,
		DryRun,
		vec![
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(super::Constants::Destination::Rust),
				Producer,
				Renderer: "Codegen::Generator::Identity::BuildInfo::RenderRust/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(::Identity::BuildInfo::Render::Rust::Fn(&Info)
						.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(super::Constants::Destination::TypeScript),
				Producer,
				Renderer: "Codegen::Generator::Identity::BuildInfo::RenderTypeScript/1",
				Material: Material.clone(),
				Render: Box::new(|| {
					Ok(::Identity::BuildInfo::Render::TypeScript::Fn(&Info)
						.into_bytes())
				}),
			},
			::CodegenOutput::Output::Batch::Job {
				At: LandRoot.join(super::Constants::Destination::Docs),
				Producer,
				Renderer: "Codegen::Generator::Identity::BuildInfo::RenderDocs/1",
				Material,
				Render: Box::new(|| {
					Ok(::Identity::BuildInfo::Render::Docs::Fn(&Info)
						.into_bytes())
				}),
			},
		],
	)?;

	Changed |= Write_Tauri(LandRoot, &Info, DryRun)?;

	Ok(Changed)
}

fn Write_Tauri(
	LandRoot: &Path,

	Info: &::Identity::BuildInfo::Model::Struct,

	DryRun: bool,
) -> ErrorResultType<bool> {
	// The tracked `tauri.conf.json` is a Rest fact snapshot input
	// (`Rest::Fact::Manifest::Inputs`); this splice from the product version is
	// its only writer. A build script must never rewrite it (the Cargo package
	// version here invalidated the fact input digest on every Mountain build).
	let At = LandRoot.join(super::Constants::Destination::Tauri);

	let Material = Emit::Skip::Digest_Material(&[&Info.Version]);

	let Emitted = Emit::Skip::Fn(
		LandRoot,
		&At,
		super::Constants::Producer::Const,
		"Codegen::Generator::Identity::BuildInfo::Tauri/1",
		&Material,
		DryRun,
		|| {
			let Current = Hosted::Scan::File::Text(&At)?;

			let Next =
				Splice_Version(&Current, &Info.Version).ok_or_else(|| {
					RuntimeErrorEnum::Manifest(format!(
						"BuildInfo: {} has no top-level \"version\" string",
						At.display()
					))
				})?;

			Ok(Next.into_bytes())
		},
	)?;

	Ok(Emitted.Changed)
}

/// Replace the string value of the last top-level `"version"` member, keeping
/// every other byte of the document (indentation, key order, trailing
/// newline) unchanged. Returns `None` when the document has no `"version"`
/// string.
fn Splice_Version(Text: &str, Version: &str) -> Option<String> {
	if {
		let Eliminated: serde_json::Value = serde_json::from_str(Text).ok()?;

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

use ::Generator::{
	Codegen::Engine::Emit,
	Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum},
};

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
