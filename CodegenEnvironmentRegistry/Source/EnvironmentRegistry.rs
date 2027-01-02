//! # CodegenEnvironmentRegistry::EnvironmentRegistry: project the typed environment registry to Rust and TypeScript accessors
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the generated Rust
//!   typed accessors from `Hosted::Environment::Render::Rust()` into
//!   `Substrate/Hosted/Source/Environment/Typed.rs`, the generated TypeScript
//!   compatibility barrel from `Hosted::Environment::Render::TypeScript()` into
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry.ts`, the compact
//!   generic reader/writer module
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts` from
//!   `Hosted::Environment::Render::TypeScript_Reader()`, and one compact
//!   per-owner accessor module
//!   `Element/Common/TypeScript/Generated/EnvironmentRegistry/<Owner>.ts` for
//!   every `Hosted::Environment::Render::Owners()` entry from
//!   `Hosted::Environment::Render::TypeScript_Owner(Owner)` (Runtime, Process
//!   and BuildDefine rows, including the `Capture`/`Emit` telemetry switches),
//!   writing only when
//!   the bytes differ and `DryRun` is false, and return whether any file
//!   changed.
//! - `MUST` derive every byte from the one authored row table in
//!   `Substrate/Hosted/Source/Environment/Registry.rs` (mechanism: the Hosted
//!   renderers are the only source of text; no variable name, default or
//!   allowed value is repeated here).
//! - `MUST` write the renderer bytes verbatim so the checked-in projections
//!   stay byte-identical to the `environment-registry` validator (mechanism:
//!   `Hosted::File::Writes::WriteChanged` writes raw bytes, never a re-stamped banner;
//!   the renderers own the canonical provenance line).
//! - Each projection probes the shared `Hosted::Stage::Cache` through
//!   `Output::Batch::Verbatim`/`Emit::Skip::Begin` with the canonical registry
//!   material, renderer identity and producer before rendering; a hit whose
//!   existing output still has its recorded SHA-256 skips rendering and
//!   writing, missed projections render concurrently on the bounded ordered
//!   pool, then write verbatim through `Hosted::File::Writes::WriteChanged` in
//!   declaration order (or compare on a dry run) and record their pre-render
//!   markers on a real run.
//! - After the projections, `CodegenOutput::Output::Prune::Fn` deletes every
//!   file under `Element/Common/TypeScript/Generated/EnvironmentRegistry` that
//!   is not `Reader.ts` or a current `<Owner>.ts`, so a removed owner leaves no
//!   stale module behind (a dry run reports it without deleting).
//! - Refuses a write failure as `Enum::Manifest`.
//!
//! ## Limits
//!
//! - Does not author or validate rows; the registry owns the rows, and the
//!   `environment-registry` validator checks freshness and the raw-read
//!   ratchet.
//! - No post-formatting step: the renderers emit tab-indented, LF-terminated
//!   output.
//!
//! Schema index: `EnvironmentRegistry` declares the generated environment
//! accessor projections.

/// Emit the generated Rust and TypeScript environment accessors.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Rust_At = LandRoot.join("Substrate/Hosted/Source/Environment/Typed.rs");

	let TypeScript_At = LandRoot
		.join("Element/Common/TypeScript/Generated/EnvironmentRegistry.ts");

	let TypeScript_Reader_At = LandRoot.join(
		"Element/Common/TypeScript/Generated/EnvironmentRegistry/Reader.ts",
	);

	let Producer = "Maintain Codegen EnvironmentRegistry";

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
			"environment-registry",
		]);

	let mut Jobs: Vec<::CodegenOutput::Output::Batch::Verbatim_Job> = vec![
		::CodegenOutput::Output::Batch::Verbatim_Job {
			At: Rust_At,

			Producer,

			Renderer: "Codegen::Generator::EnvironmentRegistry::RenderRust/1",

			Material: Material.clone(),

			Label: "environment registry rust projection",

			Render: Box::new(|| Hosted::Environment::Render::Rust()),
		},
		::CodegenOutput::Output::Batch::Verbatim_Job {
			At: TypeScript_At,

			Producer,

			Renderer: "Codegen::Generator::EnvironmentRegistry::RenderTypeScript/1",

			Material: Material.clone(),

			Label: "environment registry typescript projection",

			Render: Box::new(|| Hosted::Environment::Render::TypeScript()),
		},
		::CodegenOutput::Output::Batch::Verbatim_Job {
			At: TypeScript_Reader_At,

			Producer,

			Renderer: "Codegen::Generator::EnvironmentRegistry::RenderTypeScriptReader/1",

			Material: Material.clone(),

			Label: "environment registry typescript reader projection",

			Render: Box::new(|| {
				Hosted::Environment::Render::TypeScript_Reader()
			}),
		},
	];

	for Owner in Hosted::Environment::Render::Owners() {
		let Relative = format!(
			"Element/Common/TypeScript/Generated/EnvironmentRegistry/{Owner}.ts"
		);

		let Owner_Material =
			::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&[
				Material.as_str(),
				Owner,
			]);

		Jobs.push(::CodegenOutput::Output::Batch::Verbatim_Job {
			At: LandRoot.join(&Relative),
			Producer,
			Renderer: "Codegen::Generator::EnvironmentRegistry::RenderTypeScriptOwner/1",
			Material: Owner_Material,
			Label: "environment registry typescript owner projection",
			Render: Box::new(move || {
				Hosted::Environment::Render::TypeScript_Owner(Owner)
			}),
		});
	}

	let mut Changed =
		::CodegenOutput::Output::Batch::Verbatim(LandRoot, DryRun, Jobs)?;

	let mut Keep: Vec<String> =
		Vec::with_capacity(Hosted::Environment::Render::Owners().len() + 1);

	Keep.push(String::from("Reader.ts"));

	for Owner in Hosted::Environment::Render::Owners() {
		Keep.push(format!("{Owner}.ts"));
	}

	Changed |= ::CodegenOutput::Output::Prune::Fn(
		&LandRoot
			.join("Element/Common/TypeScript/Generated/EnvironmentRegistry"),
		&Keep,
		DryRun,
		"environment registry",
	)?;

	Ok(Changed)
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
