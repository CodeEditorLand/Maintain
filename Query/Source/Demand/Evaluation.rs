//! # Query::Demand::Evaluation: the tracked lowering of one pinned source and its import closure
//!
//! ## Contract
//!
//! - `Lower::Fn(Database, Input) -> String`: lowers one pinned source and its
//!   imported class modules into a behavioral projection inside a tracked Salsa
//!   function, carrying either the projection or the refusal reason in
//!   `Lowered::EvaluationLowered`.
//! - `SourceInput::EvaluationSourceInput`: the interned source and its pinned
//!   import closure one lowering reads.
//! - `Dependency::Struct`: one imported module with the exported class names
//!   the importer names.
//! - `Locate::Fn`: resolves a relative TypeScript import specifier to candidate
//!   pinned locators; `Locate::Package` does the same for a bare specifier as a
//!   path below `src/`, and `Locate::Specifier` dispatches between them.
//! - `Refused::Fn`: serialises a refusal so the tracked function can carry it.
//! - `Lowered::EvaluationLowered`: the serialisable projection-or-refusal
//!   envelope.
//!
//! ## Limits
//!
//! - Resolves exported classes and enums through relative imports and bare
//!   specifiers that name an existing pinned blob below `src/`; an external
//!   package, an imported interface, constant or function, and a local alias
//!   that renames a type are skipped.
//! - Does not qualify the lowering; the reply's status is `Candidate`.
//!
//! Schema index: `Evaluation` declares its six private leaves.

pub mod Dependency;

pub mod Locate;

pub mod Lower;

pub mod Lowered;

pub mod Refused;

pub mod SourceInput;
