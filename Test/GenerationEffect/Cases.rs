//! # Test::GenerationEffect::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Artifact_Machine_Commit_Applies_Write_Then_Record`, `Codegen_Generators_Share_One_Write_Stage`, `Delete_Effect_Removes_File_And_Dry_Run_Keeps_It`, `Emit_Write_Builds_And_Applies_Write_Effect`, `Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not`, `Watch_Effect_Records_Intent_Without_Writing`, `Write_Effect_Compares_Bytes_Exactly`, `Write_Effect_Dry_Run_Compares_Without_Writing`, `Write_Effect_TypeScript_Validates_Through_Tsrs_Gate`, `Write_Effect_Writes_Through_Eliminate_And_Reports_Change`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Artifact_Machine_Commit_Applies_Write_Then_Record;

pub mod Codegen_Generators_Share_One_Write_Stage;

pub mod Delete_Effect_Removes_File_And_Dry_Run_Keeps_It;

pub mod Emit_Write_Builds_And_Applies_Write_Effect;

pub mod Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not;

pub mod Watch_Effect_Records_Intent_Without_Writing;

pub mod Write_Effect_Compares_Bytes_Exactly;

pub mod Write_Effect_Dry_Run_Compares_Without_Writing;

pub mod Write_Effect_TypeScript_Validates_Through_Tsrs_Gate;

pub mod Write_Effect_Writes_Through_Eliminate_And_Reports_Change;
