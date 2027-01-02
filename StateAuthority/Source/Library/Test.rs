//! # StateAuthority::Test: the state-authority matrix unit tests
//!
//! ## Contract
//!
//! - `Publish`: publish restores a verified section object and refuses a corrupt one.
//! - `Scan`: registration scanning resolves, refuses and skips adapter channel properties.
//! - `Policy`: authored policy parsing and adapter channel resolution.
//! - `DomMirror`: DOM mirror event resolution.
//! - `Gate`: native-RPC gate fact derivation.
//! - `Source`: real Sky bridge sources resolve adapter channels and the terminal gate.
//! - `Support`: shared scratch-root and store-row fixtures.
//!
//! ## Limits
//!
//! - Every test body, assertion and negative control is preserved verbatim from the
//!   single-file test module; helpers are shared leaves.

#[path = "Test/DomMirror.rs"]
pub mod DomMirror;

#[path = "Test/Gate.rs"]
pub mod Gate;

#[path = "Test/Policy.rs"]
pub mod Policy;

#[path = "Test/Publish.rs"]
pub mod Publish;

#[path = "Test/Scan.rs"]
pub mod Scan;

#[path = "Test/Source.rs"]
pub mod Source;

#[path = "Test/Support.rs"]
pub mod Support;
