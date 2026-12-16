//! # Repository::Remote: one remote, read the same way
//!
//! ## What this is
//!
//! The relations every verb needs before it can act on a remote: the URL it
//! holds.
//!
//! ## Why it exists
//!
//! `Pin`, `Configure` and `Identity` each read `find_remote(name).url()` with
//! their own chain. One relation means a remote that is absent and a remote
//! that carries no URL are the same `None` everywhere.
//!
//! Schema index: `Remote` declares the relation and its child.

pub mod Fetch;

pub mod Push;

pub mod URL;
