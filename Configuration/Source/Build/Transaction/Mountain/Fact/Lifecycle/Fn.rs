//! # Build::Transaction::Mountain::Fact::Lifecycle::Fn: Render the generated module from the fact file.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/Lifecycle.rs` from the `lifecyclePhase` fact
//!   as `quote!` tokens printed through `Hosted::Code::Pretty`.
//! - `MUST` emit the selected phases in declaration order as `u8` consts and
//!   refuse a value that does not fit `u8`.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitLifecycle` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed, or
/// naming a selected symbol that the fact does not carry or a value that does
/// not fit `u8`.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let Parsed:Vec<Common::LifecyclePhase::Row::Row> =
		serde_json::from_str(&Text).map_err(|Each| {
			let mut Message = String::new();

			let _ = write!(Message, "{}: {Each}", At.display());

			Message
		})?;

	let mut Items:Vec<TokenStream> = Vec::new();

	for Name in Selected {
		let Row = Find(&Parsed, Name, At)?;

		let Value = u8::try_from(Row.Value).map_err(|_| {
			let mut Message = String::new();

			let _ = write!(
				Message,
				"{}: {Name} value {} does not fit u8",
				At.display(),
				Row.Value
			);

			Message
		})?;

		let mut Doc = String::new();

		let _ = write!(Doc, " `{Name}` from `{}`.", Row.Origin);

		let Name = format_ident!("{}", Name);

		let Number = Literal::u8_unsuffixed(Value);

		Items.push(quote! {
			#[doc = #Doc]
			pub const #Name: u8 = #Number;
		});
	}

	let Tokens = quote! { #(#Items)* };

	Ok(Hosted::Code::Pretty::Fn(
		Tokens,
		"// Upstream lifecycle phases derived by Maintain Build Mountain from \
		 Rest's\n// lifecyclePhase fact.\n",
	))
}

use std::fmt::Write as _;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;
use proc_macro2::{Literal, TokenStream};
use quote::{format_ident, quote};

use crate::Build::Transaction::Mountain::Fact::Lifecycle::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Selected::Const as Selected;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::EmitLifecycle::Fn as EmitLifecycle;
use crate::Build::Transaction::Mountain::Fact::Lifecycle::Find::Fn as Find;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
