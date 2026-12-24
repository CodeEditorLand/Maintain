//! # Repository::RemoteAccess::Access::Remote: one remote, read the same way
//!
//! ## Contract
//!
//! - `MUST NOT` hold a definition; the children own the remote relations
//!   (mechanism: declaration-only file).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Fetch`, `Head`, `Push` and `URL`
//!   own the relations.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Fetch;

pub mod Head;

pub mod Push;

pub mod URL;
