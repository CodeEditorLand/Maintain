//! # Codegen::Output::Tier::Fn: emit the tier mirror from the one capability table
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: render the tier mirror
//!   from the one `Capabilities` table through the TypeScript machine over the
//!   authored `Tier.ts` skeleton, write it through
//!   `Generator::Codegen::Engine::Emit::Write` when its bytes differ and `DryRun` is
//!   false, and return whether it changed.
//! - The render runs only on a pre-render cache miss: `Emit::Skip::Fn` probes the
//!   shared `Hosted::Stage::Cache` with the canonical capability-row/skeleton
//!   material, the renderer identity and the producer; a hit whose existing
//!   mirror still has its recorded SHA-256 returns unchanged without calling
//!   `Render::Fn`, and a miss renders, writes through the one write stage and
//!   records the pre-render marker on a real run.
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
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let mut Emits:Vec<::Generator::Codegen::Engine::Emit::Struct::Struct> =
		Vec::new();

	let Capabilities = super::Table::Capabilities::All();

	let mut Parts:Vec<String> = Capabilities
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

	let Refs:Vec<&str> = Parts.iter().map(String::as_str).collect();

	let Material =
		::Generator::Codegen::Engine::Emit::Skip::Digest_Material(&Refs);

	for (Element, Relative) in super::Table::Mirrors::Const {
		Emits.push(::Generator::Codegen::Engine::Emit::Skip::Fn(
			LandRoot,
			&LandRoot.join(Relative),
			super::Constants::Producer::Const,
			"Codegen::Output::Tier::Render/1",
			&Material,
			DryRun,
			|| Ok(super::Render::Fn(Element)?.into_bytes()),
		)?);
	}

	Ok(::Generator::Codegen::Engine::Show::Fn("tier", &Emits))
}

use std::path::Path;

use ::Generator::Runtime::Error::Result::Type;
