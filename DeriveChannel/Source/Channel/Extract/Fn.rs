//! # DeriveChannel::Channel::Extract::Fn: Read the first event table the `Macro` invocation states.
//!
//! ## Contract
//!
//! - `Fn`: Read the first event table the `Macro` invocation states.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract`; the parent module owns the
//!   shared contract.

/// Read the first event table the `Macro` invocation states.
///
/// # Errors
///
/// Returns `Err` when `Text` does not parse, the invocation body is not a
/// `Variant => "wire"` table, or no top-level invocation of `Macro` exists.
pub fn Fn(
	Text: &str,

	Path: &str,

	Macro: &str,
) -> Result<Vec<Event::ProjectEventRow>, Vec<String>> {
	let Source = M!(Take_Ok(syn::parse_file(Text), Each, Each, {
		return Err(vec![format!("{Path}: {Each}")]);
	}));

	for Each in &Source.items {
		match Each {
			syn::Item::Macro(Value) => {
				match Value.mac.path.is_ident(Macro) {
					true => {
						return Ok(M!(Take_Ok(
							Value.mac.parse_body::<Table>(),
							Each,
							Each,
							{
								return Err(vec![format!("{Path}: {Each}")]);
							}
						))
						.Pair
						.into_iter()
						.map(|(Variant, Wire)| {
							Event::ProjectEventRow { Variant, Wire }
						})
						.collect());
					},

					false => {},
				}
			},

			_ => {},
		}
	}

	Err(vec![format!("{Path}: no `{Macro}` invocation")])
}

use crate::Channel::{Extract::Table::ExtractTable as Table, Project::Event};
