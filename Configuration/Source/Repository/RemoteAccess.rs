//! # Repository::RemoteAccess: the remotes and the access they use
//!
//! ## Contract
//!
//! - `Schema index`: declares `Access` (reading a remote, its URL and the
//!   `gh` seam) and `Auth` (credentials, the `Source` remote and its
//!   transport).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Access;

pub mod Auth;
