
//! # Configuration::Feature: one declared feature flag
//!
//! ## What this is
//!
//! The description of a feature, its default value, and the features it
//! depends on.
//!
//! ## Why it exists
//!
//! A profile turns features on and off by name, and a name with no
//! declaration has no default. Declaring each flag once means the resolver
//! can answer for every flag a profile mentions.
//!
//! ## What it refuses
//!
//! - A flag without a default: `None` resolves to off.
//! - A derived key: every field pins the shipped spelling, including
//!   `depends_on`.
//! - A dependency order: this declares the edge, not the traversal.

use serde::Deserialize;

pub mod Environment;

/// One declared feature flag.
#[derive(Debug, Deserialize, Clone)]
pub struct Struct {
	/// The prose that describes the feature.
	#[serde(rename = "description")]
	pub Description:Option<String>,

	/// The value the feature takes when a profile does not state one.
	#[serde(rename = "default")]
	pub Default:Option<bool>,

	/// The features this one requires.
	#[serde(rename = "depends_on")]
	pub DependsOn:Option<Vec<String>>,
}
