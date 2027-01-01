//! # Build::Driver::Substitute::Render::Write_Contract: Write the contract text to `Target/Substitute/Contract.rs`.

/// Write the contract text to `Target/Substitute/Contract.rs`.
pub(crate) fn Fn(Context:&Context, Text:&str) -> Result<(), String> {

	let At = Context.Root.join("Target/Substitute/Contract.rs");

	Hosted::File::WriteChanged::Fn(&At, Text).map_err(|Cause| {
		format!("contract refused: cannot write `{}`: {Cause}", At.display())
	})?;

	let _ = Hosted::Scan::Cache::Invalidate_Any(&At);

	Ok(())
}

use crate::Build::Driver::{
	Substitute::{
		Contract::{
			Context::ContractContextRowType as Context,
		},
		Hook::{
			Contract::Fn as Contract,
		},
	},
};

use self::Fn as Write_Contract;
