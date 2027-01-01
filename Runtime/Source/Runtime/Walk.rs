//! # Runtime::Walk: the work-stealing directory walk
//!
//! ## Contract
//!
//! - `Fn::Fn(<Root>, <Fence>, <Visit>) -> Found::WalkFound`: walks `Root` in
//!   parallel, asks `Fence` whether a directory may be entered, and asks
//!   `Visit` whether a reached entry belongs in the answer.
//! - `MUST` ask `Fence` only for a directory, and `MUST NOT` open a directory
//!   `Fence` refused.
//! - `MUST` ask `Visit` for every entry the walk reached, and return the kept
//!   paths sorted and de-duplicated.
//! - `MUST NOT` follow a symbolic link: the entry is built from
//!   `DirEntry::file_type`, which reports the link, not its target.
//! - `MUST` count every entry the walk reached in `Scanned`, including the ones
//!   `Visit` refused.
//!
//! ## Limits
//!
//! - Does not report a directory or entry the read fails on: that entry is
//!   skipped and the walk continues.
//! - Does not guarantee a record of the tree for an unwind: a panicking visitor
//!   resumes in the caller.
//!
//! Implementation detail: `Shared::WalkShared`, `Working::WalkWorking` and
//! `Shared::Next::Fn` are used by `Fn::Fn` alone. The two callbacks and the
//! answer are the public surface.
//!
//! Schema index: `Walk` declares the walk, its entry, its answer, its fence
//! and its private work-stealing state.

#[path = "Walk/Entry.rs"]
pub mod Entry;

#[path = "Walk/Found.rs"]
pub mod Found;

#[path = "Walk/Fn.rs"]
pub mod Fn;

#[path = "Walk/Shared.rs"]
pub mod Shared;

#[path = "Walk/Skip.rs"]
pub mod Skip;

#[path = "Walk/Source.rs"]
pub mod Source;

#[path = "Walk/Working.rs"]
pub mod Working;
