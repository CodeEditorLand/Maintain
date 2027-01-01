//! # CLI::Root: the parser that owns the verb
//!
//! ## Contract
//!
//! - `CLIRootRow`: the clap root parser named `Feature` with one optional
//!   `CLI::Verb::CLIVerbEnum` subcommand.
//! - `MUST` an absent verb yield `None`; `CLI::Run::Fn` refuses it (mechanism:
//!   `Option` field).
//! - Refuses a global flag table: the parser has no flag fields; flags belong
//!   to the verb that reads them (mechanism: struct shape).
//!
//! ## Limits
//!
//! - Does not validate or dispatch the verb; `CLI::Run::Fn` owns dispatch.
//! - Does not define the verb set; `CLI::Verb::CLIVerbEnum` owns it.
//! - Nothing at this level: declaration file.
//!
//! Because: clap derives a parser from a struct while the verbs are an enum;
//! this struct is the single carrier of that enum.

/// The root parser: the program name and its one optional verb.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Feature",
	version = crate::CLI::Version::Identity,
	about = "Feature: resolve a mechanism request into a Cargo feature list"
)]
pub struct CLIRootRow {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb: Option<crate::CLI::Verb::CLIVerbEnum>,
}

// Canonical IntakeCLIRootRow Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	CLIRootRowKind,
	"IntakeCLIRootRow",
	CLIRootRow,
	Columns = ["Verb"]
);
/// Canonical Container row for one CLIRootRow.
pub type CLIRootRowContainer = Carrier::Row<CLIRootRowKind>;

/// Type alias expected by `Hosted::CLI_Main!`.
pub type Struct = CLIRootRow;

impl CLIRootRow {
	/// Wraps this CLIRootRow row as one canonical Container row.
	pub fn As_Container(&self) -> CLIRootRowContainer {
		CLIRootRowContainer::From_Body(
			String::from("IntakeCLIRootRow"),
			self.clone(),
		)
	}
}

use clap::Parser;
