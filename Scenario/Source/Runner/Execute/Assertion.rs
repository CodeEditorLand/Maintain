//! # Scenario::Runner::Execute::Assertion: pure note and typed assertion actions
//!
//! ## Contract
//!
//! - Declares the pure actions: `Note` (return the note text), `AssertEqual`
//!   (compare two string arguments), `Assert` (evaluate typed assertions over
//!   an actual JSON value or captured observation) and `ConformanceAssert`
//!   (evaluate conformance invariants over captured observations).
//! - Each leaf evaluates one action against the step arguments and captured
//!   observations through `Scenario::Assertion` or `Scenario::Conformance`.
//!
//! ## Limits
//!
//! - Reads observations and evaluates typed rules; launches nothing.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Assert;

pub mod AssertEqual;

pub mod ConformanceAssert;

pub mod Note;
