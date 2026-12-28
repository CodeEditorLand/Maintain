//! # Code::Form::Land: read a Rust snippet and resolve every `when("...")`
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: our own syntax: a Rust
//!   snippet read by `Syntactic::Rust::Fn::Fn`; every `when("...")` resolved.
//!
//! ## Limits
//!
//! - One leaf of `Code::Form`; the parent module owns the shared contract.

/// Our own syntax: a Rust snippet read by `Syntactic::Rust::Fn::Fn`; every
/// `when("...")` resolved.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Snippet = Rest.trim();

	if Snippet.is_empty() {
		println!("usage: land <rust snippet>");

		return Ok(());
	}

	match Syntactic::Rust::Fn::Fn(Snippet) {
		Ok(Summary) => {
			println!(
				"{} \\ {} byte(s) \\ {} item(s) \\ {} import(s)",

				Summary.Language,

				Summary.Bytes,

				Summary.Items.len(),

				Summary.Imports.len()
			);

			for Item in &Summary.Items {
				println!("  {:<8} {}", Item.Kind, Item.Name);
			}

			for Import in &Summary.Imports {
				println!("  use {}", Import);
			}
		},

		Err(Why) => println!("code: snippet does not parse: {Why}"),
	}

	// Every `when("flag")` in the snippet is our rail syntax; resolve each.
	let Mut = Snippet.to_string();

	let mut From = 0;

	while let Some(At) = Mut[From..].find("when(\"") {
		let Start = From + At + 6;

		match Mut[Start..].find('"') {
			Some(End) => {
				super::Resolve_Flag::Fn(Store, &Mut[Start..Start + End])?;

				From = Start + End + 1;
			},

			None => {
				break;
			},
		}
	}

	Ok(())
}

use std::path::Path;
