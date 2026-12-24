//! # Query::Demand::Evaluation: the tracked lowering of one pinned source
//!
//! ## Contract
//!
//! - `Lower::Fn(Database, Input) -> String`: lowers one pinned source into a
//!   behavioral projection inside a tracked Salsa function, carrying either
//!   the projection or the refusal reason in `Lowered::Enum`.
//! - `SourceInput::Struct`: the interned source one lowering reads.
//! - `NoImports::Struct`: the pilot's only parse visitor, refusing a module
//!   that carries an import.
//! - `Refused::Fn`: serialises a refusal so the tracked function can carry it.
//! - `Lowered::Enum`: the serialisable projection-or-refusal envelope.
//!
//! ## Limits
//!
//! - Does not resolve the import closure; a module carrying an import is
//!   refused.
//! - Does not qualify the lowering; the reply's status is `Candidate`.
//!
//! Schema index: `Evaluation` declares its five private leaves.

pub mod Lower;

pub mod Lowered;

pub mod NoImports;

pub mod Refused;

pub mod SourceInput;
