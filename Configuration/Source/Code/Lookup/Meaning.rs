//! # Code::Lookup::Meaning: parse a TypeScript snippet and mark holes
//!
//! ## Contract
//!
//! - `Fn(Store:&Path, Rest:&str) -> Result<(), String>`: parse a TypeScript
//!   snippet and mark each item as known or a hole.
//!
//! ## Limits
//!
//! - One leaf of `Code::Lookup`; the parent module owns the shared contract.

/// Parse a TypeScript snippet and mark each item as known or a hole.
pub(crate) fn Fn(Store:&Path, Rest:&str) -> Result<(), String> {

	let Snippet = Rest.trim();

	if Snippet.is_empty() {
		println!("usage: meaning <typescript snippet>");

		return Ok(());
	}

	match Syntactic::TypeScript::Read::Fn::Fn(Snippet) {
		Ok(Summary) => {
			println!(
				"{} \\ {} byte(s) \\ {} item(s) \\ {} import(s)",

				Summary.Body.Language,

				Summary.Body.Bytes,

				Summary.Body.Items.len(),

				Summary.Body.Imports.len()
			);

			let Known_Rows = super::Rows::Fn(Store)?;

			for Item in &Summary.Body.Items {
				match Known_Rows.iter().find(|Each| Each.Name == Item.Body.Name) {
					Some(Each) => {
						println!(
							"  {:<8} {:<28} known: {} @ {}:{} ({} member(s))",

							Item.Body.Kind,

							Item.Body.Name,

							Each.Kind,

							Each.Module,

							Each.Line.unwrap_or(0),

							Each.Members.len()
						)
					},

					None => {
						println!(
							"  {:<8} {:<28} hole: not in the VSCode schema",

							Item.Body.Kind, Item.Body.Name
						)
					},
				}
			}

			for Import in &Summary.Body.Imports {
				println!("  import {}", Import);
			}
		},

		Err(Why) => println!("code: snippet does not parse: {Why}"),
	}

	Ok(())
}

use std::path::Path;
