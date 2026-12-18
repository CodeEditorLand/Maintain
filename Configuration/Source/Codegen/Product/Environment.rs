//! # Codegen::Product::Environment: resolve the `.env.Land*` environment
//!
//! ## What this is
//!
//! The merge of every `.env.Land*` file into one map: the root file, the
//! production root, each domain overlay and its production sibling, then the
//! caller's own exported variables.
//!
//! ## Why it exists
//!
//! `product.json` is the one document every Element reads, and the build
//! used to produce it by sourcing `.env.Land*` in a shell. That made the
//! document depend on a shell's expansion rules and on a second
//! interpreter. This pass reads the same files and parses them without a
//! shell, so the generator is one binary and one pass.
//!
//! The parse is deliberately small: `key=value`, `#` comments, single and
//! double quotes, and `export` as an optional prefix. A value that needs
//! shell expansion is refused with the key that needs it, because a
//! generator that guessed would write a string the shell never produced.
//!
//! ## What it refuses
//!
//! - A shell: no value is re-parsed, so a `$` or a backtick outside single
//!   quotes is a refusal rather than an empty expansion.
//! - A guessed order: the files are read in the order the shell sourced them,
//!   so a later overlay still wins.
//! - A silent skip: a line that is not `key=value` names its file and line.
//!
//! Implementation detail: the file order and strict parser live in
//! `Connective::Environment::Resolve_Map`; this module keeps only the product
//! caller-key policy (`Caller`, `CallerKey`) and adapts the result type.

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
pub fn Fn(LandRoot:&Path) -> Type<BBTreeMap<String, String>> {
	WithProduction(LandRoot, Production::Fn())
}

/// Resolve the same set with an explicit production answer.
pub fn WithProduction(
	LandRoot:&Path,

	Release:bool,
) -> Type<BBTreeMap<String, String>> {
	let Resolved =
		Connective::Environment::Resolve_Map(LandRoot, Release, CallerKey)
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
