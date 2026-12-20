//! # Eliminate: Maintain's wrapper around the `Eliminate` library
//!
//! ## Contract
//!
//! - `Schema index`: re-exports the `Eliminate` crate's text-level inliner
//!   (`Error`, `Fallback`, `Options`, `Result`, `Source`, `Stats`, `Transform`,
//!   `TypeScript`) and adds Maintain's filesystem layer: `Format`, `Process`
//!   and `Run`.
//! - `MUST` keep every text transform in the `Eliminate` crate; this module
//!   owns only the walk, the formatter, the counters and the CLI verb.
//! - `MUST` let an emitter inline its own output by calling
//!   `Eliminate::Source::Fn(Text, FilePath, Options)` before writing.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Run` owns the verb and `Process`
//!   owns the walk.
//!
//! Because: the same inliner is a library every emitter can call, so
//! generated trees never need a post-hoc tree-wide pass.

pub use ::Eliminate::{
	Error,
	Fallback,
	Options,
	Result,
	Source,
	Stats,
	Transform,
	TypeScript,
};

pub mod Format;

pub mod Process;

pub mod Run;
