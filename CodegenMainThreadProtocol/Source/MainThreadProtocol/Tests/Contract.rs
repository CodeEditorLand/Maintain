//! # CodegenMainThreadProtocol::MainThreadProtocol::Tests::Contract: contract validation tests
//!
//! ## Limits
//! - Test category barrel; each child owns its test.

pub mod AcceptsExplicitNonOverlappingSplit;

pub mod RejectsImplicitBothPaths;

pub mod RejectsMissingExplicitFields;

pub mod RejectsSplitWithoutNonOverlappingSideEffect;
