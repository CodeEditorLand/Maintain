//! # Fixture::Environment::Cosmetic::Command_Collector: collects command ids and their lines from one parsed module
//!
//! ## Contract
//!
//! - `Command_Collector`: visitor that records dotted command ids and their
//!   1-based line numbers from one parsed module; `Extract` constructs it.
//!
//! ## Limits
//!
//! - Recognises `registerCommand`, `APICommand`, `*_ID`/`*COMMAND_ID`
//!   declarations and `id`/`ID` properties; other command shapes are ignored.

pub mod Is_Register;

pub mod Looks;

pub mod Push;

pub mod Visit;

/// Collects command ids and their lines from one parsed module.
pub struct CosmeticCommand_Collector<'a> {
	pub Text: &'a str,

	pub Rows: Vec<(String, Option<u32>)>,

	pub Consts: BBTreeMap<String, String>,
}

use bbtree::unsync::BBTreeMap;
