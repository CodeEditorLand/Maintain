//! # Build::Driver::Substitute::Render::Ident: Make a member name usable as a Rust identifier: drop a leading `*`, keep

/// Make a member name usable as a Rust identifier: drop a leading `*`, keep
/// ASCII alphanumerics and `_`, map anything else to `_`.
pub(crate) fn Fn(Name:&str) -> String {

	let Trimmed = Name.trim_start_matches('*');

	let Clean:String = Trimmed
		.chars()
		.map(|Each| {
			match Each.is_ascii_alphanumeric() || Each == '_' {
				true => Each,

				false => '_',
			}
		})
		.collect();

	match Clean.is_empty() {
		true => String::from("member"),

		false => Clean,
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
			Member_Name::Fn as Member_Name,
			Rust_Type::Fn as Rust_Type,
			Visible::Fn as Visible,
			Write_Contract::Fn as Write_Contract,
		},
	},
};

use self::Fn as Ident;
