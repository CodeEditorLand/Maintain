//! # Derive::Command::Project: the registration records
//!
//! ## What this is
//!
//! Three records: one registration, one menu contribution, and the extraction
//! that holds both plus everything it could not classify.
//!
//! ## Why it exists
//!
//! A registration installs a handler; a contribution references a command from
//! a menu. Keeping them apart is the whole point - collapsing them is how a
//! group name became a command id in the existing catalogue.
//!
//! ## What it refuses
//!
//! - A merged record: the contribution names a menu and a command, the
//!   registration names a command and a handler kind.
//! - A silent skip: an unresolved call is carried, not dropped.
//!
//! Schema index: `Project` declares the records.

pub mod Contribution;

pub mod Extraction;

pub mod Registration;

/// The record schema these values are written against.
pub const SCHEMA:&str = "Land.Command.Registration/0";
