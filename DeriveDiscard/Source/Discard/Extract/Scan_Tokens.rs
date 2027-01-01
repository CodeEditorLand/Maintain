//! # DeriveDiscard::Discard::Extract::Scan_Tokens: Walk one macro token stream for acknowledgement calls.
//!
//! ## Contract
//!
//! - `Fn`: Walk one macro token stream for acknowledgement calls.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDiscard::Discard::Extract`; the parent module owns the
//!   shared contract.

/// Walk one macro token stream for acknowledgement calls.
pub fn Fn(
	Tokens: &proc_macro2::TokenStream,

	File: &str,

	Found: &mut Vec<crate::Discard::Project::Record::ProjectRecordRow>,
) {
	let List: Vec<proc_macro2::TokenTree> =
		Tokens.clone().into_iter().collect();

	let mut Index = 0;

	while Index < List.len() {
		match &List[Index] {
			proc_macro2::TokenTree::Ident(Value)
				if Value.to_string() == "Ack" =>
			{
				let mut Cursor = Index + 1;

				while Cursor < List.len() {
					match &List[Cursor] {
						proc_macro2::TokenTree::Punct(Value)
							if Value.as_char() == ':' =>
						{
							Cursor += 1;
						},

						proc_macro2::TokenTree::Ident(Value)
							if Value.to_string() == "Fn" =>
						{
							Cursor += 1;
						},

						proc_macro2::TokenTree::Group(Group) => {
							Scan_Ack(Group.stream(), File, Found);

							break;
						},

						_ => break,
					}
				}
			},

			proc_macro2::TokenTree::Group(Group) => {
				Fn(&Group.stream(), File, Found);
			},

			_ => {},
		}

		Index += 1;
	}
}

use crate::Discard::{Extract::Scan_Ack::Fn as Scan_Ack, Project::Record};
