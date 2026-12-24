//! # Build::Driver::Substitute::Render::Ident: Make a member name usable as a Rust identifier: drop a leading `*`, keep

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Ident;
use crate::Build::Driver::Substitute::Contract::Producer::Const as Producer;
use crate::Build::Driver::Substitute::Contract::Context::Struct as Context;
use crate::Build::Driver::Substitute::Hook::Resolve::Fn as Resolve;
use crate::Build::Driver::Substitute::Render::Rust_Type::Fn as Rust_Type;
use crate::Build::Driver::Substitute::Render::Write_Contract::Fn as Write_Contract;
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
