//! # Build::Driver::Substitute::Contract::Modifiers: Modifier words that the member extractor may record as a member's name.

/// Modifier words that the member extractor may record as a member's name.
pub(crate) const Const:&[&str] = &[
	"async",

	"static",

	"get",

	"set",

	"public",

	"private",

	"protected",

	"readonly",

	"declare",

	"abstract",

	"override",
];

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use crate::Build::Driver::{
	Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome},
	Substitute::{
		Contract::{Context::Struct as Context, Producer::Const as Producer},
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
			Write_Contract::Fn as Write_Contract,
		},
	},
};

use self::Const as Modifiers;
