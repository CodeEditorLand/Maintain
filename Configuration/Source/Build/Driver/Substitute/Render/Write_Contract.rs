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
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Write_Contract;
use crate::Build::Driver::Substitute::Contract::Producer::Const as Producer;
use crate::Build::Driver::Substitute::Contract::Context::Struct as Context;
use crate::Build::Driver::Substitute::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Substitute::Render::Rust_Type::Fn as Rust_Type;
use crate::Build::Driver::Substitute::Render::Ident::Fn as Ident;
use crate::Build::Driver::Substitute::Contract::Modifiers::Const as Modifiers;
use crate::Build::Driver::Substitute::Render::Member_Name::Fn as Member_Name;
use crate::Build::Driver::Substitute::Render::Visible::Fn as Visible;
use crate::Build::Driver::Substitute::Hook::Contract::Fn as Contract;
use crate::Build::Driver::Substitute::Hook::Lower::Fn as Lower;
use crate::Build::Driver::Substitute::Hook::Wire::Fn as Wire;
use crate::Build::Driver::Substitute::Hook::Verify::Fn as Verify;
use crate::Build::Driver::Substitute::Hook::Settle::Fn as Settle;
use crate::Build::Driver::Substitute::Pipeline::Handler_For::Fn as Handler_For;
use crate::Build::Driver::Substitute::Pipeline::Run::Fn as Run;
use crate::Build::Driver::Substitute::Pipeline::CLI::Fn as CLI;
