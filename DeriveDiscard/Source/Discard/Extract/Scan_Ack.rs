//! # DeriveDiscard::Discard::Extract::Scan_Ack: Walk the argument group of one `Ack` call for a reason literal.
//!
//! ## Contract
//!
//! - `Fn`: Walk the argument group of one `Ack` call for a
//!   `Reason::DiscardReasonRow::New` or `Reason::New` literal.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDiscard::Discard::Extract`; the parent module owns the
//!   shared contract.

/// Walk the argument group of one `Ack` call for a reason literal.
pub fn Fn(
	Tokens: proc_macro2::TokenStream,

	File: &str,

	Found: &mut Vec<crate::Discard::Project::Record::ProjectRecordRow>,
) {
	let List: Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Index = 0;

	while Index < List.len() {
		if let proc_macro2::TokenTree::Ident(Value) = &List[Index] {
			if Value.to_string() == "New" {
				if let Some(proc_macro2::TokenTree::Group(Group)) =
					List.get(Index + 1)
				{
					if let Some(Reason) = First_Literal(Group.stream()) {
						Found.push(
							crate::Discard::Project::Record::ProjectRecordRow {
								Reason,

								File: File.to_string(),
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

use crate::Discard::{
	Extract::First_Literal::Fn as First_Literal,
	Project::Record,
};
