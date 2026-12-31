//! # Release::Bump::Config::Version: The key a package declares its own version under.

/// The key a package declares its own version under.
pub const Const:&str = "version";

use toml_edit::{
	Value,
	value,
};
