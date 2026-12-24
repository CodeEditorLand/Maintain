//! # Policy::Scope::Discover::Support::Walk: walk filters and manifest records
//!
//! ## Contract
//!
//! - Declares `Classify`, `Fences`, `Keep`, `Names` and `Record`: the walk
//!   fences, the admitted manifest names and the manifest record builder.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub(in crate::Policy::Scope::Discover) mod Classify;

pub(in crate::Policy::Scope::Discover) mod Fences;

pub(in crate::Policy::Scope::Discover) mod Keep;

pub(in crate::Policy::Scope::Discover) mod Names;

pub(in crate::Policy::Scope::Discover) mod Record;
