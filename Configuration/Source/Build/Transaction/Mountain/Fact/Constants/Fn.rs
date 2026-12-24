//! # Build::Transaction::Mountain::Fact::Constants::Fn: Render the generated module from the fact file.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/Constants.rs` from the `constants` fact as
//!   `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` sort the parsed rows by `Name` then `Origin` before selecting, so a
//!   duplicated symbol resolves to the same row, and emit the managed-settings
//!   basename const after the selected consts.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitConstants` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed, or
/// naming a selected symbol that the fact does not carry.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let mut Parsed:Vec<Rest::Fact::Upstream::Constants::Row::Struct> =
		serde_json::from_str(&Text).map_err(|Each| {
			let mut Message = String::new();

			let _ = write!(Message, "{}: {Each}", At.display());

			Message
		})?;

	// Rest merges per-file scans in walk order; sort so a duplicated symbol
	// (e.g. FOLDER_SETTINGS_PATH in configuration.ts and preferences.ts)
	// always resolves to the same row.
	Parsed.sort_by(|A, B| A.Name.cmp(&B.Name).then(A.Origin.cmp(&B.Origin)));

	let mut Items:Vec<TokenStream> = Vec::new();

	for (Symbol, Name) in Selected {
		let Row = Find(&Parsed, Symbol, At)?;

		let mut Doc = String::new();

		let _ =
			write!(Doc, " `{Symbol}` from `{}` ({}).", Row.Family, Row.Origin);

		let Name = format_ident!("{}", Name);

		let Value = Row.Value.as_str();

		Items.push(quote! {
			#[doc = #Doc]
			pub const #Name: &str = #Value;
		});
	}

	let PathRow = Find(&Parsed, ManagedSettingsPathSymbol, At)?;

	let FileName =
		PathRow.Value.rsplit(['/', '\\']).next().unwrap_or(&PathRow.Value);

	let mut Doc = String::new();

	let _ = write!(
		Doc,
		" Basename of `{ManagedSettingsPathSymbol}` ({}).",
		PathRow.Origin
	);

	let Name = format_ident!("{}", ManagedSettingsFileNameConst);

	Items.push(quote! {
		#[doc = #Doc]
		pub const #Name: &str = #FileName;
	});

	let Tokens = quote! { #(#Items)* };

	Ok(Hosted::Code::Pretty::Fn(
		Tokens,
		"// Upstream constants derived by Maintain Build Mountain from Rest's\n\
		 // constants fact.\n",
	))
}

use std::fmt::Write as _;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::Build::Transaction::Mountain::Fact::Constants::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Constants::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Constants::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsPathSymbol::Const as ManagedSettingsPathSymbol;
use crate::Build::Transaction::Mountain::Fact::Constants::ManagedSettingsFileNameConst::Const as ManagedSettingsFileNameConst;
use crate::Build::Transaction::Mountain::Fact::Constants::EmitConstants::Fn as EmitConstants;
use crate::Build::Transaction::Mountain::Fact::Constants::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
