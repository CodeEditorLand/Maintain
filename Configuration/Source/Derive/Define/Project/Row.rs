//! # Derive::Define::Project::Row: one build-time define and its derivation
//!
//! ## Contract
//!
//! - `Struct`: one `(Define, Env, Default, Kind)` row, in declaration order.
//! - `MUST` keep the four source strings verbatim; the row is data, not an
//!   evaluation (mechanism: plain `String` fields).
//!
//! ## Limits
//!
//! - Does not validate `Kind` against the closed union `Dev | Build | Env`; the
//!   consumer mirror's type is the gate.
//! - Does not resolve the environment variable `Env` or the default value.

use serde::{Deserialize, Serialize};

/// One build-time define row.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// The identifier the bundler substitutes (`__DEV__`,
	/// `import.meta.env.Render`).
	pub Define:String,

	/// The environment variable that supplies the value.
	pub Env:String,

	/// The fallback when the environment variable is absent.
	pub Default:String,

	/// The derivation kind: `Dev`, `Build` or `Env`.
	pub Kind:String,
}
