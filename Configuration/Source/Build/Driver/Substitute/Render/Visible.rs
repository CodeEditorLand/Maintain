//! # Build::Driver::Substitute::Render::Visible: Whether a schema member belongs on the public service contract: private,

/// Whether a schema member belongs on the public service contract: private,
/// protected and `declare` members and constructors are left out.
pub(crate) fn Fn(Member:&Store::Contract::Schema::Member) -> bool {

	let Signature = Member.Signature.trim_start();

	if Signature.starts_with("private ")

		|| Signature.starts_with("protected ")

		|| Signature.starts_with("declare ")

	{
		return false;
	}

	!matches!(
		Member.Name.as_str(),

		"private" | "protected" | "declare" | "constructor"
	)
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
			Write_Contract::Fn as Write_Contract,
		},
	},
};

use self::Fn as Visible;
