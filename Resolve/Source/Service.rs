//! # Resolve::Service: one service, as the producer derived it
//!
//! ## Contract
//!
//! - `ResolveService`: one service, as the producer derived it: `ID`, `Symbol`,
//!   `Module`, `Side`, `Dependents` and `Resolution`.
//!
//! ## Limits
//!
//! - A plain data shape; `Load::Fn` parses it and `Fn::Fn` ranks it.

/// One service, as the producer derived it.
#[derive(Debug, Clone, Deserialize)]
pub struct ResolveService {

	/// The fact's own key, pinned to the producer's `ID` spelling.
	#[serde(rename = "ID")]
	pub ID: String,

	/// The symbol the service is exposed as; empty when absent.
	#[serde(default)]
	pub Symbol: String,

	/// The module that declares the service; empty when absent.
	#[serde(default)]
	pub Module: String,

	/// The side the service runs on, `node` or `browser`; empty when absent.
	#[serde(default)]
	pub Side: String,

	/// How many services depend on this one; zero when absent.
	#[serde(default)]
	pub Dependents: usize,

	/// How the container resolves it. Absent means the fact cannot become a
	/// record.
	#[serde(default)]
	pub Resolution: Option<Resolution::ResolveResolution>,
}

use serde::Deserialize;

use super::Resolution;
