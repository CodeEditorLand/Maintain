//! # Codegen::Verb: the closed set of code-generation operations
//!
//! ## What this is
//!
//! The four operations the `Codegen` command accepts, and the word each one
//! is called by on the command line and in the help text.
//!
//! ## Why it exists
//!
//! A maintainer types one of these, and every one of them is a different
//! generator over the same tree: the product document, the identity
//! fan-out, the route manifest, and the cross-Element sync. Naming them as
//! variants means `--DryRun` is honoured by one dispatcher instead of being
//! re-implemented per generator, and the help text is the set rather than a
//! list kept beside it.
//!
//! ## What it refuses
//!
//! - A free-form name: the parser accepts only these variants.
//! - A second list: the dispatcher matches this enum exhaustively.
//! - Behaviour: an operation names what to generate, never how.

use clap::ValueEnum;

/// One code-generation operation the `Codegen` verb dispatches.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum Enum {
	/// Merge the `Product*` variables into `product.json`.
	#[value(name = "Product")]
	Product,

	/// Emit the typed identity and fan the product document out.
	#[value(name = "Identity")]
	Identity,

	/// Emit the three-tier route manifest and its coverage report.
	#[value(name = "Route")]
	Route,

	/// Emit the handler registry and the Sky channel mirror.
	#[value(name = "Sync")]
	Sync,

	/// Extract one upstream operation and write its Plan.
	#[value(name = "Contract")]
	Contract,

	/// Compare the Plan against the Export that claims it.
	#[value(name = "Reconcile")]
	Reconcile,

	/// Emit the Cocoon and Wind tier mirrors from one capability table.
	#[value(name = "Tier")]
	Tier,

	/// Emit the Cocoon Node fs → Mountain channel table.
	#[value(name = "NodeShim")]
	NodeShim,

	/// Emit the Wind SwallowMap rule table from the Provider rows.
	#[value(name = "SwallowRules")]
	SwallowRules,
}
