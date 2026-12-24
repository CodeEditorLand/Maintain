//! # Codegen::Output::Transport::Rust::Names: the `String::from("...")` list of one name list
//!
//! ## Contract
//!
//! - `Fn(Names:&[String]) -> String`: the `String::from("...")` list of one
//!   name list.

/// The `String::from("...")` list of one name list.
pub fn Fn(Names:&[String]) -> String {
	Names
		.iter()
		.map(|Each| format!("String::from({})", super::Quote::Fn(Each)))
		.collect::<Vec<String>>()
		.join(", ")
}
