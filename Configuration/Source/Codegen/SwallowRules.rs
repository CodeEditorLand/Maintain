//! # Codegen::SwallowRules: the Wind SwallowMap rule table from Provider rows
//!
//! ## Contract
//!
//! - `Render(Providers:&[Store::Provider::Type]) -> Result<String, String>`:
//!   patch the authored `SwallowRules.ts` skeleton's `Rules` array through the
//!   TypeScript machine with one typed inline object per
//!   `Store::Provider::Swallow_Rules` row.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the provider rows
//!   from `Target/Knowledge.redb` when the legacy store exists, otherwise
//!   derive them through `Derive::Provider::Fn` from `Common::Route::Swallow`,
//!   validate each, render, and write `Target` only when the text differs and
//!   `DryRun` is false.
//! - `MUST` validate every provider before writing (mechanism: loop over
//!   `Providers` with `?`).
//! - `MUST NOT` write in a dry run (mechanism: `if DryRun` early return).
//! - Refuses an unreadable store, an invalid provider or a write failure as
//!   `Enum::Manifest` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Treats an unreadable existing target as absent (mechanism: `Default` after
//!   `read_to_string`), so it reports a change and rewrites.
//! - Does not check the result of `create_dir_all` on the parent directory.
//! - Does not verify the generated TypeScript compiles.
//!
//! Because: one generator over the store makes the runtime shim's rules a
//! projection of the provider rows instead of a hand-written table.
//!
//! Implementation detail: `Target` is used by `Fn` alone.

use std::path::Path;

use Syntactic::TypeScript::Model::Value;

use crate::Runtime::Error::{Enum, Result::Type};

/// The provenance producer stamped on the SwallowRules mirror.
const Producer:&str = "Maintain Codegen SwallowRules";

/// The generated SwallowMap rule table.
const Target:&str = "Element/Wind/Source/Generated/SwallowRules.ts";

/// The authored `SwallowRules.ts` skeleton the TypeScript machine patches.
const Skeleton:&str = include_str!("SwallowRules.ts");

/// Render the TypeScript module text from the provider rows.
///
/// # Errors
///
/// Returns the TypeScript parse or round-trip refusal.
pub fn Render(Providers:&[Store::Provider::Type]) -> Result<String, String> {
	let Rules:Vec<Value> = Store::Provider::Swallow_Rules(Providers)
		.into_iter()
		.map(|(Pattern, Action, Redirect)| {
			Value::InlineObject(vec![
				("pattern".to_string(), Value::String(Pattern)),
				("action".to_string(), Value::String(Action)),
				("redirectTo".to_string(), Value::String(Redirect)),
			])
		})
		.collect();

	let Patches:[(String, Value); 1] =
		[("Rules".to_string(), Value::Array_Inline(Rules))];

	Syntactic::TypeScript::Machine::Run(Skeleton, &Patches)
}

/// Emit the Wind SwallowMap rule table from the store's provider rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the store cannot be read, a provider fails
/// validation, or the target cannot be written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let StorePath = LandRoot.join("Target").join("Knowledge.redb");

	// R17: the store is legacy-only; without it the provider rows are derived
	// from `Common::Route::Swallow`, the single declaration of the policy.
	let Providers = match crate::Build::Fact::Legacy() && StorePath.is_file() {
		true => {
			Store::Provider::Read(&StorePath).map_err(|Why| {
				Enum::Manifest(format!(
					"swallow rules: providers not read: {Why}"
				))
			})?
		},

		false => {
			crate::Derive::Provider::Fn(LandRoot).map_err(|Why| {
				Enum::Manifest(format!("swallow rules: {Why}"))
			})?
		},
	};

	for Each in &Providers {
		Store::Provider::Validate(Path::new(""), Each)
			.map_err(|Why| Enum::Manifest(format!("swallow rules: {Why}")))?;
	}

	let Rendered = Render(&Providers).map_err(Enum::Manifest)?;

	let Text = super::Table::Validate("SwallowRules", &Rendered)?;

	let TargetPath = LandRoot.join(Target);

	match super::Table::Differs(&TargetPath, Text.as_bytes(), Producer)? {
		false => return Ok(false),

		true => {},
	}

	if DryRun {
		return Ok(true);
	}

	super::Table::Write(&TargetPath, &Text, Producer)?;

	Ok(true)
}
