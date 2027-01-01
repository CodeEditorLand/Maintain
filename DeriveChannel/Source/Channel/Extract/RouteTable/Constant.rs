//! # DeriveChannel::Channel::Extract::RouteTable::Constant: The initialiser of one named constant, following an out-of-line module.
//!
//! ## Contract
//!
//! - `Fn`: the initialiser of `Name` inside `Items`, following an out-of-line
//!   `#[path]` module's `Const` leaf when the constant lives in its own file.
//!
//! ## Limits
//!
//! - One leaf of `DeriveChannel::Channel::Extract::RouteTable`; the parent
//!   module owns the shared contract.

/// The initialiser of `Name` inside `Items`, following an out-of-line
/// `#[path]` module's `Const` leaf when the constant lives in its own file.
pub fn Fn(
	LandRoot: &StdPath,

	Items: &[syn::Item],

	Directory: &StdPath,

	Name: &str,
) -> Result<Option<syn::Expr>, Vec<String>> {
	if let Some(Expr) = super::Const::Fn(Items, Name) {
		return Ok(Some(Expr.clone()));
	}

	let Module = Items.iter().find_map(|Item| {
		match Item {
			syn::Item::Mod(Value) if Value.ident == Name => Some(Value),

			_ => None,
		}
	});

	let Some(Module) = Module else {
		return Ok(None);
	};

	if let Some((_, SubItems)) = &Module.content {
		return Ok(super::Const::Fn(SubItems, "Const").cloned());
	}

	let Relative =
		super::PathAttr::Fn(Module).unwrap_or_else(|| format!("{Name}.rs"));

	let Relative =
		Hosted::Path::Slash::Fn(&Directory.join(&Relative).to_string_lossy());

	let Parsed = super::ParseModule::Fn(LandRoot, &Relative)?;

	Ok(super::Const::Fn(&Parsed.items, "Const").cloned())
}

use std::path::Path as StdPath;
