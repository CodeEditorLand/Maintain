//! # CodegenProduct::Product::Environment::Fn: resolve the `.env.Land*` environment
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path) -> Type<BBTreeMap<String, String>>`: resolve the
//!   `.env.Land*` environment with the production answer from `Production::Fn`.
//! - Refuses a malformed environment file or a value needing shell expansion
//!   (mechanism: `WithProduction::Fn` error mapped to `Enum::Refused`).
//!
//! ## Limits
//!
//! - Does not parse or order `.env.Land*` files itself;
//!   `Compositional::Environment::Resolve::Resolve_Map::Fn` owns the file order
//!   and strict parser.

/// Read every `.env.Land*` file and resolve one environment.
///
/// # Errors
///
/// Returns `Enum::Refused` when a file cannot be read or parsed, or needs
/// shell expansion.
pub fn Fn(LandRoot:&Path) -> ErrorResultType<BBTreeMap<String, String>> {

	super::WithProduction::Fn(LandRoot, crate::Product::Production::Fn())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use ::Generator::Runtime::Error::Result::ErrorResultType;
