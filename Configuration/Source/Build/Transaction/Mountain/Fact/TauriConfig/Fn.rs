//! # Build::Transaction::Mountain::Fact::TauriConfig::Fn: Render the generated module from the fact file.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/TauriConfig.rs` from the `tauriConfig` fact
//!   as `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` sort the parsed rows by `Key` then `Origin` before selecting, emit
//!   the selected string rows in declaration order, and refuse a selected key
//!   whose kind is not `string`.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitTauriConfig` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed, or
/// naming a selected key that the fact does not carry or that is not a
/// string.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let mut Parsed:Vec<Common::TauriConfig::Row::Row> =
		serde_json::from_str(&Text).map_err(|Each| {
			let mut Message = String::new();

			let _ = write!(Message, "{}: {Each}", At.display());

			Message
		})?;

	// Rest walks the config in document order; sort so a duplicated key
	// always resolves to the same row.
	Parsed.sort_by(|A, B| A.Key.cmp(&B.Key).then(A.Origin.cmp(&B.Origin)));

	let mut Items:Vec<TokenStream> = Vec::new();

	for (Key, Name) in Selected {
		let Row = Find(&Parsed, Key, At)?;

		if Row.Kind != "string" {
			let mut Message = String::new();

			let _ = write!(
				Message,
				"{}: {Key} is {} not string",
				At.display(),
				Row.Kind
			);

			return Err(Message);
		}

		let mut Doc = String::new();

		let _ = write!(Doc, " `{Key}` ({}).", Row.Origin);

		let Name = format_ident!("{}", Name);

		let Value = Row.Value.as_str();

		Items.push(quote! {
			#[doc = #Doc]
			pub const #Name: &str = #Value;
		});
	}

	let Tokens = quote! { #(#Items)* };

	Ok(Hosted::Code::Pretty::Fn(
		Tokens,
		"// Tauri configuration values derived by Maintain Build Mountain from \
		 Rest's\n// tauriConfig fact.\n",
	))
}

use std::fmt::Write as _;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;
use proc_macro2::TokenStream;
use quote::{format_ident, quote};

use crate::Build::Transaction::Mountain::Fact::TauriConfig::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::EmitTauriConfig::Fn as EmitTauriConfig;
use crate::Build::Transaction::Mountain::Fact::TauriConfig::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
