//! # Contract::Tests::Render: renderer, invariant and parallel-render tests
//!
//! ## Contract
//!
//! - `Are_Deterministic_And_Provenanced` proves the runtime, shared, family,
//!   TypeScript and Rust renderers are deterministic, carry the generator
//!   banner and emit the canonical Container codec surface;
//!   `Cross_Family_References_Stay_In_The_Shared_Module` proves referenced
//!   DTOs render only into the shared module; `Invariants_Report_Errors`
//!   proves schema and check invariant failures; and
//!   `Parallel_Renderers_Match_Sequential_Bytes` proves parallel rendering
//!   equals the sequential bytes.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Are_Deterministic_And_Provenanced;

pub mod Cross_Family_References_Stay_In_The_Shared_Module;

pub mod Invariants_Report_Errors;

pub mod Parallel_Renderers_Match_Sequential_Bytes;
