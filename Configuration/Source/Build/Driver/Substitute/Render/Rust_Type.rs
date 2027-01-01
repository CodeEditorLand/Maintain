//! # Build::Driver::Substitute::Render::Rust_Type: Map a lowered field type name to its Rust type.

/// Map a lowered field type name to its Rust type.
pub(crate) fn Fn(Name:&str) -> String {

	match Name {
		"U32" => String::from("u32"),

		"U64" => String::from("u64"),

		"I32" => String::from("i32"),

		"Bool" => String::from("bool"),

		"String" => String::from("String"),

		Other => Other.to_string(),
	}
}

use self::Fn as Rust_Type;
