//! # DeriveDiscard::Discard::Extract::Reason_Of: The reason literal when one call is a `Discard::Ack::Fn(Reason::DiscardReasonRow::New("..."))`.
//!
//! ## Contract
//!
//! - `Fn`: The reason literal when one call is a
//!   `Discard::Ack::Fn(Reason::DiscardReasonRow::New("..."))` or
//!   `Discard::Ack::Fn(Reason::New("..."))`.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDiscard::Discard::Extract`; the parent module owns the shared
//!   contract.

/// The reason literal when one call is a
/// `Discard::Ack::Fn(Reason::DiscardReasonRow::New("..."))`.
pub fn Fn(Node:&syn::ExprCall) -> Option<String> {

	let Func = match &*Node.func {
		syn::Expr::Path(Value) => &Value.path,

		_ => return None,
	};

	if !(Path_Ends(Func, &["Discard", "Ack", "Fn"])
		|| Path_Ends(Func, &["Ack", "Fn"])
		|| Path_Ends(Func, &["Discard", "Ack"])
		|| Path_Ends(Func, &["Ack"]))

		|| Node.args.len() != 1
	{
		return None;
	}

	let Argument = match Node.args.first()? {
		syn::Expr::Call(Value) => Value,

		_ => return None,
	};

	let Reason = match &*Argument.func {
		syn::Expr::Path(Value) => &Value.path,

		_ => return None,
	};

	if !(Path_Ends(Reason, &["Reason", "Struct", "New"])
		|| Path_Ends(Reason, &["Struct", "New"])
		|| Path_Ends(Reason, &["Reason", "New"]))

	{
		return None;
	}

	match Argument.args.first()? {
		syn::Expr::Lit(Value) => {
			match &Value.lit {
				syn::Lit::Str(Text) => Some(Text.value()),

				_ => None,
			}
		},

		_ => None,
	}
}

use crate::Discard::Extract::Path_Ends::Fn as Path_Ends;
