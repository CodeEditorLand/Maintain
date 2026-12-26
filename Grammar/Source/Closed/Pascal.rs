//! # Grammar::Closed::Pascal: the Pascal-case command variant name
//!
//! ## Contract
//!
//! - `Fn(Name:&str) -> String`: uppercase the first ASCII character of `Name`;
//!   an acronym command name keeps its fully cased spelling (`ipc` -> `IPC`).
//!
//! ## Limits
//!
//! - One leaf of `Grammar::Closed`; the parent module owns the shared contract.

/// Uppercase the first ASCII character of `Name`; an acronym command name
/// keeps its fully cased spelling (`ipc` -> `IPC`).
pub(crate) fn Fn(Name:&str) -> String {

	match Name {
		"ipc" => return String::from("IPC"),

		_ => {},
	}

	let mut Chars = Name.chars();

	match Chars.next() {
		Some(First) => {
			format!("{}{}", First.to_ascii_uppercase(), Chars.as_str())
		},

		None => String::new(),
	}
}
