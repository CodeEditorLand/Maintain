//! # Maintain::Repository::Remote: one remote, read the same way
//!
//! ## What this is
//!
//! The relations every verb needs before it can act on a remote: the URL it
//! holds; `Pin`, `Configure` and `Identity` each read `find_remote(name).url()`
//! through one relation so absent and URL-less remotes are the same `None`
//! everywhere.
//!
//! ## What it refuses
//!
//! - Nothing at this level: it is a declaration file; the children (`Fetch`,
//!   `Push`, `URL`) own the relations.
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Fetch;

pub mod Head;

pub mod Push;

pub mod URL;
