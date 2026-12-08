//! # CLI::Root: the parser that owns the verb
//!
//! ## What this is
//!
//! The clap entry point: a program named `Maintain` whose single optional
//! argument is the verb the binary runs.
//!
//! ## Why it exists
//!
//! clap derives a parser from a struct, while the verbs are an enum. This
//! file is the one struct that carries the enum, so `main` parses and
//! dispatches without a second argument table.
//!
//! ## What it refuses
//!
//! - A global flag table: a flag belongs to the verb that reads it.
//! - A required verb: an absent verb dispatches nothing and succeeds.
//! - A second `Verb` field name: the enum is `CLI::Verb::Enum`.

use clap::Parser;

/// The root parser: the program name and its one optional verb.
#[derive(Parser, Debug, Clone)]
#[command(
	name = "Maintain",
	author,
	version = crate::CLI::Version::Identity,
	about = "Land maintenance: the policy, the repositories and the manifests"
)]
pub struct Struct {
	/// The verb to run, or none when the binary was started bare.
	#[command(subcommand)]
	pub Verb:Option<crate::CLI::Verb::Enum>,
}
