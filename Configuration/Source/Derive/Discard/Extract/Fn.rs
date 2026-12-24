//! # Derive::Discard::Extract::Fn: Read every intentional null acknowledgement in one Rust module.
//!
//! ## Contract
//!
//! - `Fn`: Read every intentional null acknowledgement in one Rust module.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Discard::Extract`; the parent module owns the shared contract.

/// Read every intentional null acknowledgement in one Rust module.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse.
pub fn Fn(Text:&str, Path:&str) -> Result<Vec<crate::Derive::Discard::Project::Record::Struct>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	let mut Collector = Collector { File:Path.to_string(), Found:Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, &Source);

	Collector.Found.sort_by(|Left, Right| {
		Left.File.cmp(&Right.File).then_with(|| Left.Reason.cmp(&Right.Reason))
	});

	Collector.Found.dedup();

	Ok(Collector.Found)
}

use crate::Derive::Discard::Project::Record;

use crate::Derive::Discard::Extract::Collector::Struct as Collector;
