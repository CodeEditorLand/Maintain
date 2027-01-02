//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Support: shared test fixtures
//!
//! ## Contract
//!
//! - `SampleFact::Fn`: one sample upstream MainThread method fact.
//! - `ModuleSource::Const`: every production leaf source concatenated in the
//!   original item order for the source-text tests.
//!
//! ## Limits
//!
//! - Test support only; no production behavior.

pub mod ModuleSource;

pub mod SampleFact;
