//! # Build::Transaction::Mountain::Fact::Agent::Fn: Render the generated module from the fact file.
//!
//! ## Contract
//!
//! - `Fn(At:&Path) -> Result<String, String>`: render
//!   `Configuration/Generated/Rest/AgentDirectories.rs` from the
//!   `promptLocations` fact as `quote!` tokens printed through
//!   `Hosted::Code::Pretty`.
//! - `MUST` keep the fact rows followed by
//!   `Common::Agent::Directory::Table::Extras`, deriving `Create`, `Toggle` and
//!   `Benign` through the shared `Common::Agent::Directory` policy.
//! - `MUST NOT` splice the Rust text by hand: every item is a token tree built
//!   with `quote!` and formatted by `prettyplease`.
//!
//! ## Limits
//!
//! - Does not write the file; `EmitAgentDirectories` owns the path and write.
//! - The leading file comments are passed as the header string, not as tokens.

/// Render the generated module from the fact file.
///
/// # Errors
///
/// Returns a message naming the file when it cannot be read or parsed.
pub(crate) fn Fn(At:&Path) -> Result<String, String> {
	let Text = std::fs::read_to_string(At).map_err(|Each| {
		let mut Message = String::new();

		let _ = write!(Message, "{}: {Each}", At.display());

		Message
	})?;

	let Parsed:Vec<Common::Agent::Directory::Type::Row::Struct> =
		serde_json::from_str(&Text).map_err(|Each| {
			let mut Message = String::new();

			let _ = write!(Message, "{}: {Each}", At.display());

			Message
		})?;

	let mut Rows:Vec<TokenStream> = Vec::new();

	for Each in &Parsed {
		let (Create, Toggle) =
			Common::Agent::Directory::Policy::Create::Fn(&Each.Family, &Each.Source);

		let Path = Each.Path.strip_prefix("~/").unwrap_or(&Each.Path);

		let Origin = Each.Origin.as_str();

		Rows.push(quote! {
			Row {
				Path: #Path,
				Create: #Create,
				Benign: #Path,
				Toggle: #Toggle,
				Origin: #Origin,
			}
		});
	}

	for Each in Common::Agent::Directory::Table::Extras::Const {
		let Path = Each.Path;

		let Toggle = Each.Toggle;

		let Origin = Common::Agent::Directory::Table::Origin_Extras::Const;

		Rows.push(quote! {
			Row {
				Path: #Path,
				Create: false,
				Benign: #Path,
				Toggle: #Toggle,
				Origin: #Origin,
			}
		});
	}

	let Tokens = quote! {
		pub struct Row {
			pub Path: &'static str,
			pub Create: bool,
			pub Benign: &'static str,
			pub Toggle: &'static str,
			pub Origin: &'static str,
		}

		pub const Rows: &[Row] = &[#(#Rows),*];

		/// Whether one row is switched on (the one toggle parser).
		pub fn Enabled(Row: &Row) -> bool {
			Common::Agent::Directory::Policy::Enabled::Fn(Row.Toggle)
		}

		/// The startup directories: enabled rows with `Create`.
		pub fn Creatable() -> Vec<&'static Row> {
			Rows.iter().filter(|Row| Row.Create && Enabled(Row)).collect()
		}

		/// The benign-`ENOENT` substrings of the agent family.
		pub fn Benign() -> impl Iterator<Item = &'static str> {
			Rows.iter().map(|Row| Row.Benign).filter(|Each| !Each.is_empty())
		}
	};

	Ok(Hosted::Code::Pretty::Fn(
		Tokens,
		"// Agent and prompt directories derived by Maintain Build Mountain from \
		 Rest's\n// promptLocations fact and Common::Agent::Directory policy.\n",
	))
}

use std::fmt::Write as _;

use std::path::{Path, PathBuf};

use Compositional::Build::Build::Struct as Build;
use proc_macro2::TokenStream;
use quote::quote;

use crate::Build::Transaction::Mountain::Fact::Agent::Facts::Const as Facts;
use crate::Build::Transaction::Mountain::Fact::Agent::File::Const as File;
use crate::Build::Transaction::Mountain::Fact::Agent::EmitAgentDirectories::Fn as EmitAgentDirectories;
use crate::Build::Transaction::Mountain::Pipeline::Prepare_Frontend::Fn as Prepare_Frontend;
use crate::Build::Transaction::Mountain::Pipeline::SourceGeneratedRoot::Const as SourceGeneratedRoot;
use crate::Build::Transaction::Mountain::Pipeline::Emit_Route_Features::Fn as Emit_Route_Features;
use crate::Build::Transaction::Mountain::Pipeline::Generated::Fn as Generated;
use crate::Build::Transaction::Mountain::Pipeline::Out::Fn as Out;
use crate::Build::Transaction::Mountain::Pipeline::Require_Fact::Fn as Require_Fact;
use crate::Build::Transaction::Mountain::Pipeline::Run::Fn as Run;
