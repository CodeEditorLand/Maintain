//! # Codegen::Sync: the IPC registry mirrors, rendered from derived facts
//!
//! ## Contract
//!
//! - `Schema index`: declares the artefact children `Channel`, `ChannelEvent`,
//!   `Define`, `Discard`, `Handler`, `Route`, `SkyChannel`, `SkyEvent` and
//!   `Stub`, the shared helpers `Mirror`, `Read`, `Relative` and `Walk`, and
//!   the one entry point `Run`; owns no generator itself.
//! - `Artefact`: one rendered file before the write decision, its `Path` and
//!   `Text`.
//! - `MUST` every fact come from a `Derive` module and every TypeScript render
//!   pass go through `Codegen::Table` or the TypeScript
//!   `Syntactic::TypeScript::Machine`; this context renders and writes only
//!   (mechanism: each child calls its `Derive` owner).
//! - `MUST` the entry point stay `Run::Fn`; a new artefact is a new module plus
//!   one call there (mechanism: `Run` is the only public orchestrator).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Run` owns the dry-run and write
//!   decision and each artefact child owns its scan-to-text pass.
//! - Does not choose consumer destinations; each child names the path it writes
//!   so the migration to consumer-local projections can move one at a time.
//!
//! Because: the nine mirrors share one operation (`Maintain Codegen Sync`)
//! and one producer stamp, and the legacy verb must stay a thin renderer over
//! typed facts until the per-artefact verbs and consumer-local destinations
//! land.
//!
//! Schema index: `Sync` declares the artefact modules and their entry point.

pub mod Channel;

pub mod ChannelEvent;

pub mod Define;

pub mod Discard;

pub mod Handler;

pub mod Mirror;

pub mod Read;

pub mod Relative;

pub mod Route;

pub mod Run;

pub mod SkyChannel;

pub mod SkyEvent;

pub mod Stub;

pub mod Walk;

use std::path::PathBuf;

/// One rendered artefact before the write decision.
#[derive(Debug, Clone)]
pub struct Artefact {
	/// The destination the generator would write.
	pub Path:PathBuf,

	/// The rendered text, before inlining and provenance stamping.
	pub Text:String,
}
