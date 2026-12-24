//! # Policy::Scope::Discover::Support::Path: path matching helpers
//!
//! ## Contract
//!
//! - Declares `Below`, `Clean`, `Cleaned`, `IsVendor` and `UnderRoots`: the
//!   path spellings and root checks discovery compares against.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its helper.

pub(in crate::Policy::Scope::Discover) mod Below;

pub(in crate::Policy::Scope::Discover) mod Clean;

pub(in crate::Policy::Scope::Discover) mod Cleaned;

pub(in crate::Policy::Scope::Discover) mod IsVendor;

pub(in crate::Policy::Scope::Discover) mod UnderRoots;
