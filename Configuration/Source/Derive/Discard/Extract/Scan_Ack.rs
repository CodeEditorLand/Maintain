//! # Derive::Discard::Extract::Scan_Ack: Walk the argument group of one `Ack` call for a reason literal.
//!
//! ## Contract
//!
//! - `Fn`: Walk the argument group of one `Ack` call for a
//!   `Reason::Struct::New` or `Reason::New` literal.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Discard::Extract`; the parent module owns the shared
//!   contract.

/// Walk the argument group of one `Ack` call for a reason literal.
pub(crate) fn Fn(
	Tokens:proc_macro2::TokenStream,

	File:&str,

	Found:&mut Vec<crate::Derive::Discard::Project::Record::Struct>,
) {
	let List:Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Index = 0;

	while Index < List.len() {
		if let proc_macro2::TokenTree::Ident(Value) = &List[Index] {
			if Value.to_string() == "New" {
				if let Some(proc_macro2::TokenTree::Group(Group)) =
					List.get(Index + 1)
				{
					if let Some(Reason) = First_Literal(Group.stream()) {
						Found.push(
							crate::Derive::Discard::Project::Record::Struct {
								Reason,

								File:File.to_string(),
							},
						);
					}
				}
			}
		}

		if let proc_macro2::TokenTree::Group(Group) = &List[Index] {
			Fn(Group.stream(), File, Found);
		}

		Index += 1;
	}
}

use crate::Derive::Discard::{
	Extract::First_Literal::Fn as First_Literal,
	Project::Record,
};
