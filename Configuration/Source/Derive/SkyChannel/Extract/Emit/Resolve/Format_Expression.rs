//! # Derive::SkyChannel::Extract::Emit::Resolve::Format_Expression: The channel target a `format!` macro names.
//!
//! ## Contract
//!
//! - `Fn`: the channel target a `format!` macro names: its literal text before
//!   the first placeholder, or the whole literal when there is none.
//!
//! ## Limits
//!
//! - One leaf of `Derive::SkyChannel::Extract::Emit::Resolve`; the parent
//!   module owns the shared contract.

/// The channel target a `format!` macro names: its literal text before the
/// first placeholder, or the whole literal when there is none.
pub(crate) fn Fn(Expression:&syn::ExprMacro) -> Option<Enum> {

	if Expression.mac.path.segments.last()?.ident.to_string() != "format" {
		return None;
	}

	let Arguments = Expression
		.mac
		.parse_body_with(
			syn::punctuated::Punctuated::<syn::Expr, syn::Token![,]>::parse_terminated,
		)
		.ok()?;

	let Template = Arguments.first().and_then(crate::Derive::Table::Str::Fn)?;

	if !Template.starts_with("sky://") {
		return None;
	}

	match Template.find('{') {
		Some(At) => {
			let Prefix = &Template[..At];

			if Prefix.len() <= "sky://".len() {
				return None;
			}

			Some(Enum::Prefix(Prefix.to_string()))
		},

		None => Some(Enum::Wire(Template)),
	}
}

use crate::Derive::SkyChannel::Extract::Emit::Target::Enum;
