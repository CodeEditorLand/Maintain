
//! # Policy::Scope::Show: print the manifest table
//!
//! ## What this is
//!
//! Prints one line per manifest the policy lets the pass see, then the total.
//!
//! ## Why it exists
//!
//! The `Scopes` verb answers one question: which manifests is the pass about
//! to look at. Printing the answer here means the verb and any future reader
//! share one format.
//!
//! ## What it refuses
//!
//! - A second discovery: the query lives in `Policy::Scope::Discover`.
//! - A filtered count: the total counts what was printed.
//! - A judgement: the table reports, it never decides.
//!
//! Implementation detail: `Label` names the ecosystem word the table prints
//! and is used by `Fn` alone.

use std::path::Path;

use crate::Manifest::Kind;
use crate::Runtime::Error::Result::Type;

/// Print the manifest table one ecosystem covers, and its total.
///
/// The loop is a `for` because each line is a side effect on the terminal;
/// a combinator would obscure the order the table is printed in.
pub fn Fn(
	LandRoot:&Path,
	Resolved:&crate::Policy::Struct,
	Only:Option<Kind::Enum>,
) -> Type<()> {
	let Found = crate::Update::Ecosystem::Fn(
		&crate::Policy::Scope::Discover::Fn(LandRoot, Resolved)?,
		Only,
	);

	for Each in &Found {
		println!(
			"{}\t{}\t{}",
			Label(&Each.Kind),
			Each.Scope,
			Each.Path.display()
		);
	}

	println!("total\t{}", Found.len());

	Ok(())
}

/// The word the table prints for one ecosystem.
fn Label(Kind:&Kind::Enum) -> &'static str {
	match Kind {
		Kind::Enum::Cargo => "cargo",

		Kind::Enum::NPM => "npm",

		Kind::Enum::Python => "python",
	}
}
