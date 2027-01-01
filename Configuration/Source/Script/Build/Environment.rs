//! # Script::Build::Environment: resolve the tier environment and merge the product
//!
//! ## Contract
//!
//! - `Fn(<LandRoot>, <DryRun>) -> Type<()>`: resolves the environment through
//!   `CodegenProduct::Product::Environment`, prints the `Tier`, `Product` and
//!   `Network` sections, `CargoFeatures` and `CocoonTierDefine`, then runs
//!   `Product::Merge::Fn`.
//! - `MUST` read the `.env.Land*` files through `Codegen::Product`, never
//!   through a second parser (mechanism: `Fn` calls
//!   `Product::Environment::Fn`).
//! - `MUST NOT` write when `<DryRun>` is true (mechanism: `<DryRun>` is passed
//!   to `Product::Merge::Fn`).
//! - `MUST` derive `CargoFeatures` from `CodegenTier::Output::Tier::Features::Fn`,
//!   the capability table's one feature mapping (mechanism: the one call).
//! - Refuses an unreadable or unparsable environment (mechanism:
//!   `Enum::Refused` from `Product::Environment::Fn`) and a `define` that
//!   cannot be serialised (mechanism: `Enum::Manifest` in
//!   `Render::Define::Fn`).
//!
//! ## Limits
//!
//! - Does not export a variable to the parent process: a child cannot change
//!   its parent's environment, so the resolved set is printed.
//! - Does not validate a tier value outside the twelve pairs; an unknown value
//!   contributes no feature.
//!
//! Implementation detail: `Render::Show::Fn`, `Features`, `Render::Define::Fn`
//! and `Render::Token::Fn` are the four renderers, used by `Fn` alone.

pub mod Render;

/// Resolve the tier environment and merge the product identity.
///
/// # Errors
///
/// Returns `Enum::Refused` when the environment cannot be resolved,
/// `Enum::Manifest` when the `define` blob or the product merge cannot be
/// serialised or written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> ErrorResultType<()> {

	let Environment = Product::Environment::Fn::Fn(LandRoot)?;

	println!("environment\tproduction\t{}", Product::Production::Fn());

	crate::Script::Build::Environment::Render::Show::Fn(&Environment, "Tier");

	crate::Script::Build::Environment::Render::Show::Fn(
		&Environment,

		"Product",
	);

	crate::Script::Build::Environment::Render::Show::Fn(
		&Environment,

		"Network",
	);

	println!(
		"environment	CargoFeatures	{}",

		::CodegenTier::Output::Tier::Features::Fn(&Environment)
	);

	println!(
		"environment\tCocoonTierDefine\t{}",

		crate::Script::Build::Environment::Render::Define::Fn(&Environment)?
	);

	Product::Merge::Fn::Fn(LandRoot, DryRun)?;

	Ok(())
}

use std::path::Path;

use ::Generator::Runtime::Error::{
	RuntimeErrorEnum,
	Result::ErrorResultType,
};

use ::CodegenProduct::Product;
