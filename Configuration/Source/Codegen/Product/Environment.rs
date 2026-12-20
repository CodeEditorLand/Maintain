//! # Codegen::Product::Environment: resolve the `.env.Land*` environment
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<BBTreeMap<String, String>>`: resolve the
//!   `.env.Land*` environment with the production answer from `Production::Fn`.
//! - `WithProduction(LandRoot:&Path, Release:bool) -> Type<BBTreeMap<String,
//!   String>>`: resolve the same set with an explicit production answer.
//! - `MUST` let a caller variable win only for `Tier*`, `Product*`, `Network*`
//!   and the keys in `Caller` (mechanism: `CallerKey` passed to `Resolve_Map`).
//! - Refuses a malformed environment file or a value needing shell expansion
//!   (mechanism: `Resolve_Map` error mapped to `Enum::Refused`).
//!
//! ## Limits
//!
//! - Does not parse or order `.env.Land*` files itself;
//!   `Compositional::Environment::Resolve_Map` owns the file order and strict
//!   parser.
//! - Does not evaluate shell expansion; a `$` or backtick outside single quotes
//!   is refused by `Resolve_Map`.
//!
//! Implementation detail: the file order and strict parser live in
//! `Compositional::Environment::Resolve_Map`; this module keeps only the
//! product caller-key policy (`Caller`, `CallerKey`) and adapts the result
//! type.
//!
//! Cohesive mechanism: `Fn` delegates to `WithProduction`, and both share
//! `CallerKey`; splitting them would duplicate the caller-key policy.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::Runtime::Error::{Enum, Result::Type};

use super::Production;

/// The caller variables the shell re-applied after every file.
const Caller:&[&str] = &[
	"Disable",

	"DisableUIFixes",

	"Trace",

	"Record",

	"Inspect",

	"Smoke",

	"Pack",

	"Boot",

	"Pick",

	"Require",

	"Ship",

	"Lodge",

	"Extend",

	"Probe",

	"Skip",

	"Mute",

	"Wire",

	"Install",

	"Authorize",

	"Beam",

	"Report",

	"Throttle",

	"Buffer",

	"Batch",

	"Cap",

	"Replay",

	"Ask",

	"Brand",

	"Pipe",

	"Emit",

	"Capture",

	"LandIsProduction",
];

/// Read every `.env.Land*` file and resolve one environment.
///
/// # Errors
///
/// Returns `Enum::Refused` when a file cannot be read or parsed, or needs
/// shell expansion.
pub fn Fn(LandRoot:&Path) -> Type<BBTreeMap<String, String>> {

	WithProduction(LandRoot, Production::Fn())
}

/// Resolve the same set with an explicit production answer.
///
/// # Errors
///
/// Returns `Enum::Refused` when a file cannot be read or parsed, or needs
/// shell expansion.
pub fn WithProduction(
	LandRoot:&Path,

	Release:bool,
) -> Type<BBTreeMap<String, String>> {

	let Resolved =
		Compositional::Environment::Resolve_Map(LandRoot, Release, CallerKey)
			.map_err(Enum::Refused)?;

	let mut Out:BBTreeMap<String, String> = BBTreeMap::new();

	for (Key, Value) in Resolved {
		Out.insert(Key, Value);
	}

	Ok(Out)
}

/// Whether the caller's own exported variable wins over the files.
fn CallerKey(Key:&str) -> bool {

	Key.starts_with("Tier")

		|| Key.starts_with("Product")

		|| Key.starts_with("Network")

		|| Caller.contains(&Key)
}
