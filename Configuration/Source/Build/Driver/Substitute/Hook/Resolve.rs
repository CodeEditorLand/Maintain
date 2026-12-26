//! # Build::Driver::Substitute::Hook::Resolve: The `resolve` hook: digest the service row with its boundary holes and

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

use self::Fn as Resolve;
