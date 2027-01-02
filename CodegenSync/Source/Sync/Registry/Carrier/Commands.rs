//! # CodegenSync::Sync::Registry::Carrier::Commands: render the Mountain command rows
//!
//! ## Contract
//!
//! - `Fn(Commands:&[&Row::Struct], File:bool) -> Type<String>`: render the
//!   `Row::CommandDescriptorRow` bodies for either the `file:*` commands or the
//!   domain commands from `Common::IPC::Descriptor::Table::Commands()`,
//!   sorted by wire ascending (the order `Channel::AsStr()` binary search and
//!   `All::File::Fn()` expect), with every string through
//!   `Hosted::Code::Literal::Fn` and every declared argument through
//!   `ArgSpec`/`ArgSource`/`ArgKind`.
//! - `MUST` emit `args: &[],` for a zero-argument command and keep the
//!   authored argument source expression verbatim after
//!   `ArgSource::ArgumentSource::`.
//! - Refuses a command row without a `CommandSpec` naming its variant.
//!
//! ## Limits
//!
//! - Renders rows only; the caller splices and stamps the FileRows/DomainRows
//!   carriers.

/// Render the sorted `CommandDescriptorRow` bodies for one command partition.
///
/// # Errors
///
/// Returns `Enum::Manifest` when a command row carries no `CommandSpec`.
pub fn Fn(
	Commands: &[&Row::Struct],

	File: bool,
) -> ErrorResultType<String> {
	let mut Selected: Vec<&Row::Struct> = Commands
		.iter()
		.copied()
		.filter(|Each| Each.Wire.starts_with("file:") == File)
		.collect();

	Selected.sort_by(|Left, Right| Left.Wire.cmp(Right.Wire));

	let mut Out = String::new();

	for Each in Selected {
		let Some(Command) = Each.Command else {
			return Err(RuntimeErrorEnum::Manifest(format!(
				"carrier commands: `{}` has no CommandSpec",
				Each.Variant
			)));
		};

		Out.push_str("\tRow::CommandDescriptorRow {\n");

		Out.push_str(&format!(
			"\t\tchannel: Common::IPC::Channel::Enum::{},\n\n",
			Each.Variant
		));

		if Command.Args.is_empty() {
			Out.push_str("\t\targs: &[],\n\n");
		} else {
			Out.push_str("\t\targs: &[\n");

			for Arg in Command.Args {
				Out.push_str("\t\t\tArgSpec::ArgumentSpec {\n");

				Out.push_str(&format!(
					"\t\t\t\tname: {},\n\n",
					super::Text::Literal(Arg.Name)
				));

				Out.push_str(&format!(
					"\t\t\t\tsource: ArgSource::ArgumentSource::{},\n\n",
					Arg.Source
				));

				Out.push_str(&format!(
					"\t\t\t\tkind: ArgKind::ArgumentKind::{},\n\n",
					Arg.Kind
				));

				Out.push_str(&format!(
					"\t\t\t\trequired: {},\n",
					Arg.Required
				));

				Out.push_str("\t\t\t},\n");
			}

			Out.push_str("\t\t],\n\n");
		}

		Out.push_str(&format!(
			"\t\tresult_layout: {},\n\n",
			super::Text::Literal(Command.ResultLayout)
		));

		Out.push_str(&format!(
			"\t\ttarget: {},\n\n",
			super::Text::Literal(Command.Target)
		));

		Out.push_str(&format!(
			"\t\tcapability: {},\n\n",
			super::Text::Literal(Command.Capability)
		));

		Out.push_str(&format!(
			"\t\tcontext: Context::CommandDescriptorContext::{},\n\n",
			Command.Context
		));

		Out.push_str(&format!(
			"\t\tcontract: Contract::{},\n",
			Command.Contract
		));

		Out.push_str("\t},\n");
	}

	Ok(Out)
}

use ::Generator::Runtime::Error::{
	Result::ErrorResultType, RuntimeErrorEnum,
};

use Common::IPC::Descriptor::Row;
