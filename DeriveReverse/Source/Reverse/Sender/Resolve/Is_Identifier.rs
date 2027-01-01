//! # DeriveReverse::Reverse::Sender::Resolve::Is_Identifier: Whether `Value` is a plain Rust identifier.
//!
//! ## Contract
//!
//! - `Fn`: Whether `Value` is a plain Rust identifier.
//!
//! ## Limits
//!
//! - One leaf of `DeriveReverse::Reverse::Sender::Resolve`; the parent module owns the
//!   shared contract.

/// Whether `Value` is a plain Rust identifier.
pub fn Fn(Value:&str) -> bool {

	let mut Chars = Value.chars();

	let First = match Chars.next() {
		Some(Each) => Each,

		None => return false,
	};

	if !(First.is_ascii_alphabetic() || First == '_') {
		return false;
	}

	Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
}
