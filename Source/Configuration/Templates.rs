//! # Configuration::Templates: the values every profile starts from
//!
//! ## What this is
//!
//! The template environment: the variables a profile inherits before its own
//! values are applied.
//!
//! ## Why it exists
//!
//! Every profile needs the same handful of variables, and repeating them in
//! each profile makes a change a many-line edit. One template means a shared
//! value is written once and a profile overrides only what differs.
//!
//! ## What it refuses
//!
//! - A profile-specific value: those belong to the profile.
//! - A derived key: the block pins `env`.
//! - A default: an empty template is a value the file states.

use std::collections::HashMap;

use serde::Deserialize;

/// The template values every profile starts from.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The environment variables every profile inherits.
	#[serde(rename = "env")]
	pub Environment:HashMap<String, String>,
}
