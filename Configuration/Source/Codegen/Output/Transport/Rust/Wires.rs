//! # Codegen::Output::Transport::Rust::Wires: the `vec![...]` literal of one wire list
//!
//! ## Contract
//!
//! - `Fn(Wires:&[Wire]) -> String`: the `vec![...]` literal of one wire list;
//!   an empty list is `Vec::new()`.

use Common::Transport::Manifest::Entry::Wire;

/// The `vec![...]` literal of one wire list.
pub fn Fn(Wires:&[Wire]) -> String {
	if Wires.is_empty() {
		return String::from("Vec::new()");
	}

	let Parts:Vec<String> = Wires
		.iter()
		.map(|Each| {
			format!(
				"Common::Transport::Manifest::Entry::Wire::{}",
				Each.AsStr()
			)
		})
		.collect();

	format!("vec![{}]", Parts.join(", "))
}
