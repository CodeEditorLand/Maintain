//! # CodegenTier::Output::Tier::Fn: emit the tier mirror from the one capability table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the tier mirror
//!   from the one `Capabilities` table through the TypeScript machine over the
//!   authored `Tier.ts` skeleton, write it through
//!   `Generator::Codegen::Engine::Emit::Write` when its bytes differ and
//!   `DryRun` is false, and return whether it changed.
//! - The render runs only on a pre-render cache miss: `Output::Batch::Bytes`
//!   probes the shared `Hosted::Stage::Cache` with the canonical
//!   capability-row/skeleton material, the renderer identity and the producer;
//!   a hit whose existing mirror still has its recorded SHA-256 returns
//!   unchanged without calling `Render::Fn`, missed mirrors render concurrently
//!   on the bounded ordered pool, then write through the one write stage in
//!   declaration order and record their pre-render markers on a real run.
//! - `MUST NOT` write when `DryRun` is true (mechanism: `Emit::Write` receives
//!   `DryRun` and compares without writing).
//! - Refuses a write or comparison failure (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not generate a Cocoon mirror; `Mirrors` lists only Wind.
//! - Does not verify the generated TypeScript compiles.

/// Emit the tier mirror from the one capability table.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a capability default is not one of its
/// values, the mirror cannot be rendered, or the mirror cannot be compared or
/// written.
pub fn Fn(LandRoot: &Path, DryRun: bool) -> ErrorResultType<bool> {
	let Capabilities = super::Table::Capabilities::All();

	let mut Parts: Vec<String> = Capabilities
		.iter()
		.map(|Each| {
			format!(
				"{}\t{}\t{}",
				Each.Name,
				Each.Values.join("\u{1f}"),
				Each.Default
			)
		})
		.collect();

	Parts.push(super::Constants::Skeleton::Const.to_string());

	Parts.push(super::Constants::ResolutionMarker::Const.to_string());

	Parts.push(super::Constants::TierSentinel::Const.to_string());

	let Refs: Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&Refs);

	let Jobs: Vec<::CodegenOutput::Output::Batch::Job> =
		super::Table::Mirrors::Const
			.iter()
			.map(|(Element, Relative)| {
				::CodegenOutput::Output::Batch::Job {
					At: LandRoot.join(Relative),
					Producer: super::Constants::Producer::Const,
					Renderer: "Codegen::Output::Tier::Render/1",
					Material: Material.clone(),
					Render: Box::new(move || {
						Ok(super::Render::Fn(Element)?.into_bytes())
					}),
				}
			})
			.collect();

	let Emits =
		::CodegenOutput::Output::Batch::Bytes_Emits(LandRoot, DryRun, Jobs)?;

	Ok(::Generator::Codegen::Engine::Show::Fn("tier", &Emits))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::ErrorResultType;
