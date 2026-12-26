//! # Query::Demand::Evaluation: the tracked lowering of one pinned source and its import closure
//!
//! ## Contract
//!
//! - `Lower::Fn(Database, Input) -> String`: lowers one pinned source and its
//!   imported class modules into a behavioral projection inside a tracked Salsa
//!   function, carrying either the projection or the refusal reason in
//!   `Lowered::Enum`.
//! - `SourceInput::Struct`: the interned source and its pinned import closure
//!   one lowering reads.
//! - `Dependency::Struct`: one imported module with the exported class names
//!   the importer names.
//! - `Locate::Fn`: resolves a relative TypeScript import specifier to candidate
//!   pinned locators.
//! - `Refused::Fn`: serialises a refusal so the tracked function can carry it.
//! - `Lowered::Enum`: the serialisable projection-or-refusal envelope.
//!
//! ## Limits
//!
//! - Resolves relative imports of exported classes only; a package import and
//!   an imported interface, constant or function name no projectable type and
//!   are skipped.
//! - Does not qualify the lowering; the reply's status is `Candidate`.
//!
//! Schema index: `Evaluation` declares its six private leaves.

pub mod Dependency;

pub mod Locate;

pub mod Lower;

pub mod Lowered;

pub mod Refused;

pub mod SourceInput;
