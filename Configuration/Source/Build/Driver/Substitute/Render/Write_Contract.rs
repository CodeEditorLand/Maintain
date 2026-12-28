//! # Build::Driver::Substitute::Render::Write_Contract: Write the contract text to `Target/Substitute/Contract.rs`.

/// Write the contract text to `Target/Substitute/Contract.rs`.
pub(crate) fn Fn(Context:&Context, Text:&str) -> Result<(), String> {

	let At = Context.Root.join("Target/Substitute/Contract.rs");

	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!(
					"contract refused: cannot create `{}`: {Cause}",

					Parent.display()
				)
			})?;
		},

		None => {},
	}

	std::fs::write(&At, Text).map_err(|Cause| {
		format!("contract refused: cannot write `{}`: {Cause}", At.display())
	})
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Build::Driver::{
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
	Substitute::{
		Contract::{
			Context::Struct as Context,
			Modifiers::Const as Modifiers,
			Producer::Const as Producer,
		},
		Hook::{
			Contract::Fn as Contract,
			Lower::Fn as Lower,
			Resolve::Fn as Resolve,
			Settle::Fn as Settle,
			Verify::Fn as Verify,
			Wire::Fn as Wire,
		},
		Pipeline::{
			CLI::Fn as CLI,
			Handler_For::Fn as Handler_For,
			Run::Fn as Run,
		},
		Render::{
			Ident::Fn as Ident,
			Member_Name::Fn as Member_Name,
			Rust_Type::Fn as Rust_Type,
			Visible::Fn as Visible,
		},
	},
};

use self::Fn as Write_Contract;
