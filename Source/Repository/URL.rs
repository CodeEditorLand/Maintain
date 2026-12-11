//! # Repository::URL: the one GitHub spelling this tree uses
//!
//! ## What this is
//!
//! The relation between a remote URL as it was written and the canonical
//! `ssh://git@github.com/<owner>/<repo>.git` spelling.
//!
//! ## Why it exists
//!
//! `Configure` and `Transport` both rewrite GitHub remotes, and before this
//! relation each carried its own copy of the rule: one accepted the scp,
//! https and ssh forms, the other only https. One definition means a URL is
//! classified the same way whichever verb reads it.
//!
//! ## What it refuses
//!
//! - A non-GitHub URL: `Normalise` returns `None`, so the caller decides
//!   whether to keep it or report it.
//!
//! Schema index: `URL` declares the relation and its child.

pub mod Normalise;

pub mod Slug;
