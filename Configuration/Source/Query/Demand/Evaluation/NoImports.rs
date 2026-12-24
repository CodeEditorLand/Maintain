//! # Query::Demand::Evaluation::NoImports: the pilot's only parse visitor
//!
//! ## Contract
//!
//! - `Struct`: a parse visitor that refuses a module carrying an import.
//! - `Parse::Visit::Trait::Fn`: returns `Err` naming the unresolved import
//!   closure
//!   when the program carries an `ImportDeclaration`.
//!
//! ## Limits
//!
//! - Does not resolve any import; any import is refused.
//!
//! Schema index: `NoImports` declares its struct and its trait implementation.

pub mod ImplVisit;

/// The pilot's only parse visitor: refuse a module that carries an import.
pub(super) struct Struct;
