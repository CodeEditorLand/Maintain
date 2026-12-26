//! # Intake::Record::Context: the build identity a record is scoped to
//!
//! ## Contract
//!
//! - `Struct`: the Element package name, host triple, target triple, Cargo
//!   profile and sorted enabled features; `Cargo` reads them from Cargo's
//!   environment.
//!
//! ## Limits
//!
//! - One leaf of `Intake::Record`; the parent module owns the shared contract.

pub mod Cargo;

/// The build identity a record is scoped to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Struct {

	/// The Element package name.
	pub Element:String,

	/// The host triple the build runs on.
	pub Host:String,

	/// The target triple the build produces for.
	pub Target:String,

	/// The Cargo profile (`debug` or `release`).
	pub Profile:String,

	/// Enabled Cargo features, sorted, so the identity is order-independent.
	pub Features:Vec<String>,
}

use serde::{Deserialize, Serialize};
