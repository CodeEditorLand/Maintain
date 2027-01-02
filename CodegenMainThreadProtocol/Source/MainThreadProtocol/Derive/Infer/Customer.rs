//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer::Customer: one stock MainThread customer class
//!
//! ## Contract
//!
//! - `Struct`: one upstream stock customer class with its `File`, `Class` and
//!   extracted `$` `Methods`.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer`; the parent
//!   module owns the shared contract.

/// One stock MainThread customer class file, class name and extracted `$`
/// method set.
#[derive(Clone, Debug)]
pub struct Struct {
	pub File: String,

	pub Class: String,

	pub Methods: BBTreeSet<String>,
}

use bbtree::unsync::BBTreeSet;
