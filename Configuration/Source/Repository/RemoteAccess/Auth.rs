//! # Repository::RemoteAccess::Auth: credentials and the `Source` remote
//!
//! ## Contract
//!
//! - `Schema index`: declares `Configure` (the `Source` remote spelled one
//!   way), `Credentials` (the SSH agent every remote call uses), `Origin`
//!   (every `origin` renamed to `Source`) and `Transport` (every GitHub remote
//!   on the `ssh://` spelling).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Configure;

pub mod Credentials;

pub mod Origin;

pub mod Transport;
