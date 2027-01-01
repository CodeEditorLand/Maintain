//! # Code::Lookup::Type: print one declaration with its members and holes
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: print one declaration
//!   with its members and holes, or search for a hole when it is absent.
//!
//! ## Limits
//!
//! - One leaf of `Code::Lookup`; the parent module owns the shared contract.

/// Print one declaration with its members and holes, or search for a hole
/// when it is absent.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Name = Rest.trim();

	if Name.is_empty() {
		println!("usage: type <Name>");

		return Ok(());
	}

	match super::One::Fn(Store, Name)? {
		Some(Each) => {
			println!(
				"{} {} @ {}:{} side={} extends={} members={} holes={}",

				Each.Kind,

				Each.Name,

				Each.Module,

				Each.Line.unwrap_or(0),

				Each.Side,

				if Each.Extends.is_empty() {
					String::from("-")
				} else {
					Each.Extends.join(",")
				},

				Each.Members.len(),

				Each.Holes.len()
			);

			for Member in Each.Members.iter().take(24) {
				println!(
					"  {:<10} {:<24} {}",

					Member.Kind, Member.Name, Member.Signature
				);
			}

			if Each.Members.len() > 24 {
				println!("  ... {} more member(s)", Each.Members.len() - 24);
			}

			for Hole in Each.Holes.iter().take(12) {
				println!(
					"  hole       expected={} text={}",

					Hole.Expected, Hole.Text
				);
			}
		},

		None => super::Hole::Fn(Store, Name)?,
	}

	Ok(())
}

use std::path::Path;
