//! # CodegenProduct::Product::Environment::WithProduction: resolve the environment with an explicit release answer
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Release:bool) -> Type<BBTreeMap<String, String>>`:
//!   resolve the `.env.Land*` environment with an explicit production answer.
//! - `MUST` let a caller variable win only for `Tier*`, `Product*`, `Network*`
//!   and the keys in `Common::Environment::Keys::Caller` (mechanism:
//!   `CallerKey` passed to `Resolve_Map`).
//! - Refuses a malformed environment file or a value needing shell expansion
//!   (mechanism: `Resolve_Map` error mapped to `Enum::Refused`).
//!
//! ## Limits
//!
//! - Does not parse or order `.env.Land*` files itself;
//!   `Compositional::Environment::Resolve::Resolve_Map::Fn` owns the file order
//!   and strict parser.
//! - Does not evaluate shell expansion; a `$` or backtick outside single quotes
//!   is refused by `Resolve_Map`.

/// Resolve the same set with an explicit production answer.
///
/// # Errors
///
/// Returns `Enum::Refused` when a file cannot be read or parsed, or needs
/// shell expansion.
pub fn Fn(
	LandRoot: &Path,

	Release: bool,
) -> ErrorResultType<BBTreeMap<String, String>> {
	let Resolved = Compositional::Environment::Resolve::Resolve_Map::Fn(
		LandRoot,
		Release,
		super::CallerKey::Fn,
	)
	.map_err(RuntimeErrorEnum::Refused)?;

	let mut Out: BBTreeMap<String, String> = BBTreeMap::new();

	for (Key, Value) in Resolved {
		Out.insert(Key, Value);
	}

	Ok(Out)
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};
