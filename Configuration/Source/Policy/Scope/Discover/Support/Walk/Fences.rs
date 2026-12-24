//! # Policy::Scope::Discover::Fences: The policy's two fences, prepared once for the whole walk.
//!
//! ## Contract
//!
//! - `Struct`: The policy's two fences, prepared once for the whole walk.
//!
//! ## Limits
//!
//! - One leaf of `Policy::Scope::Discover`; the parent module owns the shared contract.

use prun::Crawl::{
	self,
	Entry::Struct as Entry,
	Request::{Respect, Struct as Request},
};

use crate::{
	Manifest::{Kind, Struct},
	Runtime::Error::Result::Type,
};

pub mod Fn;

pub mod Enter;

/// The policy's two fences, prepared once for the whole walk.
pub struct Struct {
	/// The directory names the policy keeps out of the pass, at any depth.
	Excluded:Vec<String>,

	/// Whether a write may reach into the vendored tree at all.
	Dangerous:bool,

	/// The vendored roots a write may reach, when it may.
	Repos:Vec<String>,
}
