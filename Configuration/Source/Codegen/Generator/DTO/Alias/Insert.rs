//! # Codegen::Generator::DTO::Alias::Insert: insert one alias at its module path
//!
//! ## Contract
//!
//! - `Fn(Node:&mut Struct, Path:&[String], Name:&str, Target:&str)`: insert one
//!   alias at its module path.

use super::Node::Struct;

/// Insert one alias at its module path.
pub fn Fn(Node:&mut Struct, Path:&[String], Name:&str, Target:&str) {
	if let Some((First, Rest)) = Path.split_first() {
		Fn(
			Node.Children.entry(First.clone()).or_default(),
			Rest,
			Name,
			Target,
		);
	} else {
		Node.Aliases.insert(Name.to_string(), Target.to_string());
	}
}
