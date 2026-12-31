//! # Release::Bump::Config::Name: The key a package declares its own name under.

/// The key a package declares its own name under.
pub const Const:&str = "name";

use toml_edit::{
	Value,
	value,
};
