//! # Policy::Scope::Show: print the manifest table
//!
//! ## Contract
//!
//! - `Fn(LandRoot, Resolved, Only) -> Type<()>`: prints one tab-separated line
//!   per manifest the policy lets the pass see (`ecosystem`, scope, path), then
//!   a `total` line.
//! - `MUST` print the total of the rows it printed (mechanism: `Found.len()`).
//! - Refuses a second discovery: it delegates to `Policy::Scope::Discover::Fn`
//!   (mechanism: call).
//!
//! ## Limits
//!
//! - Does not discover manifests itself; `Policy::Scope::Discover` owns the
//!   query.
//! - Does not filter the count separately from the printed rows.
//! - Does not judge or annotate the manifests; the table reports only.
//!
//! Implementation detail: `Label` names the ecosystem word the table prints
//! and is used by `Fn` alone.

use std::path::Path;

use crate::{Manifest::Kind, Runtime::Error::Result::Type};

/// Print the manifest table one ecosystem covers, and its total.
///
/// The loop is a `for` because each line is a side effect on the terminal;
/// a combinator would obscure the order the table is printed in.
///
/// # Errors
///
/// Returns an error when `Policy::Scope::Discover::Fn` cannot list manifests.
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
