//! # Derive::Discard::Extract::Scan_Tokens: Walk one macro token stream for acknowledgement calls.
//!
//! ## Contract
//!
//! - `Fn`: Walk one macro token stream for acknowledgement calls.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Discard::Extract`; the parent module owns the shared contract.

use crate::Derive::Discard::Project::Record;

use crate::Derive::Discard::Extract::Scan_Ack::Fn as Scan_Ack;

/// Walk one macro token stream for acknowledgement calls.
pub(crate) fn Fn(
	Tokens:&proc_macro2::TokenStream,

	File:&str,

	Found:&mut Vec<crate::Derive::Discard::Project::Record::Struct>,
) {
	let List:Vec<proc_macro2::TokenTree> = Tokens.clone().into_iter().collect();

	let mut Index = 0;

	while Index < List.len() {
		match &List[Index] {
			proc_macro2::TokenTree::Ident(Value)
				if Value.to_string() == "Ack" =>
			{
				if let Some(proc_macro2::TokenTree::Group(Group)) =
					List.get(Index + 1)
				{
					Scan_Ack(Group.stream(), File, Found);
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
