//! # Build::Driver::Substitute::Hook::Resolve: The `resolve` hook: digest the service row with its boundary holes and

use std::path::PathBuf;
use bbtree::unsync::BBTreeMap;
use crate::Build::Driver::Procedure::{Handler::Type as Handler, Outcome::Struct as Outcome};

use self::Fn as Resolve;
use crate::Build::Driver::Substitute::Contract::Producer::Const as Producer;
use crate::Build::Driver::Substitute::Contract::Context::Struct as Context;
use crate::Build::Driver::Substitute::Render::Rust_Type::Fn as Rust_Type;
use crate::Build::Driver::Substitute::Render::Ident::Fn as Ident;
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

/// The `resolve` hook: digest the service row with its boundary holes and
/// consumer mix.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {
	let Total:usize = Context.Consumers.values().sum();

	Ok(Outcome {
		Command:String::from("Store::Contract::Service::Read"),

		Digest:Projective::File::Digest_Of::Fn(&format!(
			"resolve|{}|{}|{}|{}",
			Context.Service, Context.Side, Context.Holes, Total
		)),

		Gate:String::from("service declared"),

		Receipt:String::new(),
	})
}
