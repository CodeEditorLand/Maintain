//! # Console::Machine: handle `machine add <machine> <from> <event> <to> <guard>`, replacing a transition with the same key
//!
//! ## Contract
//!
//! - `Fn`: handle `machine add <machine> <from> <event> <to> <guard>`,
//!   replacing a transition with the same key.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Handle `machine add <machine> <from> <event> <to> <guard>`, replacing a
/// transition with the same key.
pub fn Fn(Path: &std::path::Path, Words: &[&str]) -> Result<(), String> {
	if Words.get(1) != Some(&"add") {
		println!("usage: machine add <machine> <from> <event> <to> <guard>");

		return Ok(());
	}

	if Words.len() < 7 {
		println!("usage: machine add <machine> <from> <event> <to> <guard>");

		return Ok(());
	}

	let mut Rows = Store::Lifecycle::Machine::Read(Path)?;

	let One = Store::Lifecycle::Machine::Type {
		Event: Words[4].to_string(),

		From: Words[3].to_string(),

		Guard: Words[6].to_string(),

		Machine: Words[2].to_string(),

		To: Words[5].to_string(),
	};

	Rows.retain(|Each| Each.Key() != One.Key());

	Rows.push(One.clone());

	println!(
		"machine added: {} --{}--> {} (guard {}) \\ {} transition(s)",
		One.Machine,
		One.Event,
		One.To,
		One.Guard,
		Store::Lifecycle::Machine::Write(Path, &Rows)?
	);

	Ok(())
}

use std::io::{BufRead, Write};
