//! # GeneratorRegistry::Generator::Language: emitted source language of a generator row
//!
//! ## Contract
//!
//! - `Enum`: emitted source language of a generator row.
//!
//! ## Limits
//!
//! - One shape leaf of `GeneratorRegistry::Generator`; the parent barrel owns the shared contract.
//!
//! Schema index: this file declares its children and owns `Enum`.

pub mod From_Label;

pub mod Label;

/// One emitted source language of a generation-ledger row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Enum {
	Rust,

	TypeScript,

	Proto,

	Other,
}
