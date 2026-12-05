//=============================================================================//
// File Path: Element/Maintain/Source/Interface/Codegen/Verb.rs
//=============================================================================//
// Module: Verb
//
// Brief Description: The closed set of code-generation operations.
//
// WHY THIS EXISTS:
// ================
//
// A maintainer types one of these, and every one of them is a different
// generator over the same tree: the product document, the identity fan-out,
// the route manifest, and the cross-Element sync. Naming them as variants
// means `--dry-run` is honoured by one dispatcher instead of being
// re-implemented per generator, and the help text is the set rather than a
// list kept beside it.
//
// WHAT IT REFUSES:
// ================
//
// - A free-form name: the parser accepts only these variants.
// - A second list: the dispatcher matches this enum exhaustively.
// - Behaviour: an operation names what to generate, never how.
//=============================================================================//

use clap::ValueEnum;

/// One code-generation operation the `codegen` verb dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Verb {
	/// Merge the `Product*` variables into `product.json`.
	Product,

	/// Emit the typed identity and fan the product document out.
	Identity,

	/// Emit the three-tier route manifest and its coverage report.
	Route,

	/// Emit the handler registry and the Sky channel mirror.
	Sync,
}
