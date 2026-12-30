//! # ServiceGraph::ParseRefinedDecorators: `refineServiceDecorator` aliases
//!
//! ## Contract
//!
//! - `Fn(Text) -> BBTreeMap<String, String>`: local alias -> base decorator for
//!   `const X = refineServiceDecorator(Y)` (also `export const`, type arguments
//!   ignored). `refineServiceDecorator` returns its argument unchanged, so X
//!   and Y are the same runtime service identifier.
//! - `MUST` parse through the shared OXC boundary (`ParseFile::Fn`).
//!
//! ## Limits
//!
//! - Only `const` declarations with a bare identifier argument.

/// Parse `refineServiceDecorator` aliases: local X -> base Y.
pub fn Fn(Text:&str) -> BBTreeMap<String, String> {
	crate::ServiceGraph::ParseFile::Fn(Text, "File.ts").Refined
}

use bbtree::unsync::BBTreeMap;
