//! # Derive::IPC::Project::Operation: one channel method, as the source states it
//!
//! ## What this is
//!
//! The operation record: its schema, its semantic identity, how it is invoked,
//! its parameters, its result, and whether the call site carries a cancellation
//! token.
//!
//! ## Why it exists
//!
//! An identity of the form `VSCode.<channel>.<method>` is what a route, a
//! dispatch arm and a TypeScript projection can all be derived from. Without
//! it each consumer names the operation again, and the names drift.
//!
//! ## What it refuses
//!
//! - A source path: the identity names the semantic operation, not the file it
//!   was read from.
//! - A revision: moving the branch without changing the bytes is not a new
//!   operation.
//! - An invented effect: `Effect` is `None` until a policy states one.

use serde::{Deserialize, Serialize};

use super::{
	Cancellation::Cancellation,
	Outcome::Outcome,
	Parameter::Parameter,
};

/// One protocol operation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Operation {
	/// The record schema this value is written against.
	pub Schema:String,

	/// The semantic identity: `VSCode.<channel>.<method>`.
	pub Identity:String,

	/// How the call is invoked.
	pub Invocation:String,

	/// The parameters, in declaration order.
	#[serde(rename = "Parameters")]
	pub Parameter:Vec<Parameter>,

	/// What the call returns.
	#[serde(rename = "Result")]
	pub Outcome:Outcome,

	/// Whether the call site carries a cancellation token.
	pub Cancellation:Cancellation,

	/// A classification, when a declared policy states one.
	pub Effect:Option<String>,
}

impl crate::Identity::Canonical::sealed::Sealed for Operation {}

impl crate::Identity::Canonical::Value for Operation {}
