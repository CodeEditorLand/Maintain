//! # Build::Driver::Substitute::Hook::Wire: the `wire` hook
//!
//! ## Contract
//!
//! - `Fn(Context:&Context) -> Result<Outcome, String>`: find the channels that
//!   reach the service through `Channel::Reach`; refuse when none does, else
//!   render `Target/Substitute/Wire.rs` as `quote!` tokens through
//!   `Hosted::Code::Pretty::Fn` under a provenance header (`CHANNELS`, or
//!   `MODE` and `CONSUMERS` for an in-process node service) and digest it.
//!
//! ## Limits
//!
//! - A service with no reaching channel and no node consumers is refused.

/// The `wire` hook: find the channels that reach the service through
/// `Channel::Reach`; refuse when none does, else render the wiring note into
/// `Target/Substitute/Wire.rs` and digest it.
pub(crate) fn Fn(Context:&Context) -> Result<Outcome, String> {

	let Channels = crate::Build::Contract::Fact::Read::Fn(
		&Context.Knowledge,

		"channels",

		Store::Contract::Channel::Read,
	)
	.map_err(|Cause| format!("wire refused: channels unreadable: {Cause}"))?;

	let Services = crate::Build::Contract::Fact::Read::Fn(
		&Context.Knowledge,

		"services",

		Store::Contract::Service::Read,
	)
	.map_err(|Cause| format!("wire refused: services unreadable: {Cause}"))?;

	let Reached:Vec<String> =
		Store::Contract::Channel::Reach::Fn(&Channels, &Services)
			.into_iter()
			.filter(|(_, Service)| Service == &Context.Service)
			.map(|(Channel, _)| Channel)
			.collect();

	let (Text, Command, Gate) = match Reached.is_empty() {
		false => {
			let mut Header = Hosted::Text::Builder::Struct::New();

			Header.Line(&Hosted::Provenance::Line::Fn(Producer));

			Header.Line(&format!("// wire for {}", Context.Service));

			(
				Hosted::Code::Pretty::Fn(
					quote! {
						pub const CHANNELS: &[&str] = &[#(#Reached),*];
					},

					&Header.Finish(),
				),

				"Channel::Reach",

				"channel reach present",
			)
		},

		true => {
			let Node = Services
				.iter()
				.find(|Each| {
					format!("{}@{}", Each.ID, Each.Module) == Context.Service
				})
				.map(|Each| Each.Side == "node")
				.unwrap_or(false);

			let Consumers = crate::Build::Contract::Fact::Read::Fn(
				&Context.Knowledge,

				"consumers",

				Store::Projection::Consumer::Read,
			)
			.map_err(|Cause| {
				format!("wire refused: consumers unreadable: {Cause}")
			})?;

			let Node_Consumers = Consumers
				.iter()
				.filter(|Each| {
					Each.Service == Context.Service && Each.Context == "node"
				})
				.count();

			if Node && Node_Consumers > 0 {
				let mut Header = Hosted::Text::Builder::Struct::New();

				Header.Line(&Hosted::Provenance::Line::Fn(Producer));

				Header.Line(&format!(
					"// wire for {} (in-process)",

					Context.Service
				));

				let Count_Literal =
					proc_macro2::Literal::usize_unsuffixed(Node_Consumers);

				(
					Hosted::Code::Pretty::Fn(
						quote! {
							pub const MODE: &str = "in-process";

							pub const CONSUMERS: usize = #Count_Literal;
						},

						&Header.Finish(),
					),

					"Consumer::Node",

					"node consumers present",
				)
			} else {
				return Err(format!(
					"wire refused: no channel reaches service `{}`",

					Context.Service
				));
			}
		},
	};

	let At = Context.Root.join("Target/Substitute/Wire.rs");

	match At.parent() {
		Some(Parent) => {
			std::fs::create_dir_all(Parent).map_err(|Cause| {
				format!(
					"wire refused: cannot create `{}`: {Cause}",

					Parent.display()
				)
			})?;
		},

		None => {},
	}

	std::fs::write(&At, &Text).map_err(|Cause| {
		format!("wire refused: cannot write `{}`: {Cause}", At.display())
	})?;

	let Digest = Projective::File::Digest_Of::Fn(&Text);

	Ok(Outcome {
		Command:String::from(Command),

		Digest,

		Gate:String::from(Gate),

		Receipt:String::new(),
	})
}

use std::path::PathBuf;

use bbtree::unsync::BBTreeMap;

use quote::quote;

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

use self::Fn as Wire;
