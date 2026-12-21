//! # Codegen::SwallowRules: the Wind SwallowMap rule table from Provider rows
//!
//! ## Contract
//!
//! - `Render(Providers:&[Store::Provider::Type]) -> String`: render the
//!   TypeScript module with the `SwallowRule` interface and the `Rules` text
//!   from `Store::Provider::Swallow_Map_Text`.
//! - `Fn(LandRoot:&Path, DryRun:bool) -> Type<bool>`: read the provider rows
//!   from `Target/Knowledge.redb`, validate each, render, and write `Target`
//!   only when the text differs and `DryRun` is false.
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

use crate::Runtime::Error::{Enum, Result::Type};

/// The provenance producer stamped on the SwallowRules mirror.
const Producer:&str = "Maintain Codegen SwallowRules";

/// The generated SwallowMap rule table.
const Target:&str = "Element/Wind/Source/Generated/SwallowRules.ts";

/// Render the TypeScript module text from the provider rows.
pub fn Render(Providers:&[Store::Provider::Type]) -> String {
	let Rules:Vec<String> = Store::Provider::Swallow_Rules(Providers)
		.into_iter()
		.map(|(Pattern, Action, Redirect)| {
			Hosted::TS::InlineObject(&[
				Hosted::TS::Property("pattern", &Hosted::TS::Quote(&Pattern)),
				Hosted::TS::Property("action", &Hosted::TS::Quote(&Action)),
				Hosted::TS::Property(
					"redirectTo",
					&Hosted::TS::Quote(&Redirect),
				),
			])
		})
		.collect();

	let mut Out = Hosted::Text::Builder::New();

	Out.Line(&Hosted::TS::Export(&Hosted::TS::TypeAlias(
		"SwallowAction",
		&Hosted::TS::Union(&[
			Hosted::TS::Quote("SWALLOW"),
			Hosted::TS::Quote("PASSTHROUGH"),
			Hosted::TS::Quote("DISCARD"),
		]),
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Interface(
		"SwallowRule",
		&[
			Hosted::TS::Field("pattern", "string", false),
			Hosted::TS::Field("action", "SwallowAction", false),
			Hosted::TS::Field("redirectTo", "string", false),
		],
	)));

	Out.Line(&Hosted::TS::Blank());

	Out.Line(&Hosted::TS::Export(&Hosted::TS::Const(
		"Rules",
		None,
		&Hosted::TS::Array(&Rules),
	)));

	Out.Finish()
}

/// Emit the Wind SwallowMap rule table from the store's provider rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the store cannot be read, a provider fails
/// validation, or the target cannot be written.
pub fn Fn(LandRoot:&Path, DryRun:bool) -> Type<bool> {
	let StorePath = LandRoot.join("Target").join("Knowledge.redb");

	// R17: the store is legacy-only; without it the compiled-in Provider
	// defaults are the same rows the store is seeded from.
	let Providers = match crate::Build::Facts::Legacy() && StorePath.is_file() {
		true => {
			Store::Provider::Read(&StorePath).map_err(|Why| {
				Enum::Manifest(format!(
					"swallow rules: providers not read: {Why}"
				))
			})?
		},

		false => Store::Provider::Defaults(),
	};

	for Each in &Providers {
		Store::Provider::Validate(Path::new(""), Each)
			.map_err(|Why| Enum::Manifest(format!("swallow rules: {Why}")))?;
	}

	let Text = super::Table::Validate("SwallowRules", &Render(&Providers))?;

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
