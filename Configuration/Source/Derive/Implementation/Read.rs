//! # Derive::Implementation::Read: the implementation ledger readers
//!
//! ## Contract
//!
//! - `Schema index`: declares `JSON`, `Quoted`, `Read`, `Section`, `Tree`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Read/JSON.rs"]
pub mod JSON;

#[path = "Read/Quoted.rs"]
pub mod Quoted;

#[path = "Read/Read.rs"]
pub mod Read;

#[path = "Read/Section.rs"]
pub mod Section;

#[path = "Read/Tree.rs"]
pub mod Tree;
