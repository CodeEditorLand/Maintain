//! # ConfigurationCore::Template: the values every profile starts from
//!
//! ## Contract
//!
//! - `Struct`: the template environment `Environment`, deserialised from the
//!   key `env`.
//! - `MUST` pin the serde key to the shipped spelling `env` (mechanism:
//!   `#[serde(rename = "...")]`).
//!
//! ## Limits
//!
//! - Does not carry a profile-specific value; those belong to the profile.
//! - Does not supply a default map: an absent `env` key fails to deserialise.
//! - Does not apply the template; `Configuration::Profile::Environment::Fn`
//!   layers a profile over it.

/// The template values every profile starts from.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The environment variables every profile inherits.
	#[serde(rename = "env")]
	pub Environment:BBTreeMap<String, String>,
}

use bbtree::unsync::BBTreeMap;
use serde::Deserialize;
