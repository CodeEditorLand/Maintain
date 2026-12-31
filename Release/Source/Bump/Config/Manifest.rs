//! # Release::Bump::Config::Manifest: The manifest file name (`Cargo.toml`).

/// The manifest file name (`Cargo.toml`).
pub const Const:&str = "Cargo.toml";

use toml_edit::{
	Value,
	value,
};
