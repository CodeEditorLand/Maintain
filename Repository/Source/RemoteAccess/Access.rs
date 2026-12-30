//! # Repository::RemoteAccess::Access: reading a remote and its URL
//!
//! ## Contract
//!
//! - `Schema index`: declares `GitHub` (the one `gh` command seam), `Remote`
//!   (one remote read the same way), `URL` (the one GitHub spelling this tree
//!   uses) and `Upstream` (the remote and branch HEAD tracks).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod GitHub;

pub mod Remote;

pub mod URL;

pub mod Upstream;
