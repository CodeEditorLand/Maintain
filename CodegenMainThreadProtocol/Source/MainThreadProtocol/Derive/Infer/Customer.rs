//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer::Customer: one stock MainThread customer class
//!
//! ## Contract
//!
//! - `Struct`: `Struct`: one upstream stock customer class with its `File`, `Class` and extracted `$` `Methods`.
//!
//! ## Limits
//!
//! - One leaf of `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer`; the parent module owns the shared contract.

/// One stock MainThread customer class file, class name and extracted `$` method set.
#[derive(Clone, Debug)]
pub struct Struct {
	File: String,

	Class: String,

	Methods: BBTreeSet<String>,
}

use bbtree::unsync::BBTreeSet;
