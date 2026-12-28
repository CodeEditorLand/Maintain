//! # Build::Driver::Substitute::Render::Rust_Type: Map a lowered field type name to its Rust type.

/// Map a lowered field type name to its Rust type.
pub(crate) fn Fn(Name:&str) -> String {

	match Name {
		"U32" => String::from("u32"),

		"U64" => String::from("u64"),

		"I32" => String::from("i32"),

		"Bool" => String::from("bool"),

		"String" => String::from("String"),

		Other => Other.to_string(),
	}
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
			Visible::Fn as Visible,
			Write_Contract::Fn as Write_Contract,
		},
	},
};

use self::Fn as Rust_Type;
