//! # Test::Oracle::Member: Member cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `FiveParameterOperationKeepsEveryParameterAndItsText`,
//!   `OptionalPropertySignatureIsAMemberWithItsType`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Member/FiveParameterOperationKeepsEveryParameterAndItsText.rs"]
pub mod FiveParameterOperationKeepsEveryParameterAndItsText;

#[path = "Member/OptionalPropertySignatureIsAMemberWithItsType.rs"]
pub mod OptionalPropertySignatureIsAMemberWithItsType;
