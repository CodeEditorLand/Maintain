//! # Test::GenerationEffect::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Artifact_Machine_Commit_Applies_Write_Then_Record`,
//!   `Codegen_Generators_Share_One_Write_Stage`,
//!   `Delete_Effect_Removes_File_And_Dry_Run_Keeps_It`,
//!   `Emit_Write_Builds_And_Applies_Write_Effect`,
//!   `Pre_Render_Skip_Resolves_Outputs_Through_Stage_Cache`,
//!   `Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not`,
//!   `Watch_Effect_Records_Intent_Without_Writing`,
//!   `Write_Effect_Compares_Bytes_Exactly`,
//!   `Write_Effect_Dry_Run_Compares_Without_Writing`,
//!   `Write_Effect_Repairs_Tampered_Output_Through_Skip_Cache`,
//!   `Write_Effect_TypeScript_Validates_Through_Tsrs_Gate`,
//!   `Write_Effect_Writes_Through_Eliminate_And_Reports_Change`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/Artifact_Machine_Commit_Applies_Write_Then_Record.rs"]
pub mod Artifact_Machine_Commit_Applies_Write_Then_Record;

#[path = "Cases/Codegen_Generators_Share_One_Write_Stage.rs"]
pub mod Codegen_Generators_Share_One_Write_Stage;

#[path = "Cases/Delete_Effect_Removes_File_And_Dry_Run_Keeps_It.rs"]
pub mod Delete_Effect_Removes_File_And_Dry_Run_Keeps_It;

#[path = "Cases/Emit_Write_Builds_And_Applies_Write_Effect.rs"]
pub mod Emit_Write_Builds_And_Applies_Write_Effect;

#[path = "Cases/Pre_Render_Skip_Resolves_Outputs_Through_Stage_Cache.rs"]
pub mod Pre_Render_Skip_Resolves_Outputs_Through_Stage_Cache;

#[path = "Cases/Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not.rs"]
pub mod Record_Effect_Writes_Receipt_And_Dry_Run_Does_Not;

#[path = "Cases/Watch_Effect_Records_Intent_Without_Writing.rs"]
pub mod Watch_Effect_Records_Intent_Without_Writing;

#[path = "Cases/Write_Effect_Compares_Bytes_Exactly.rs"]
pub mod Write_Effect_Compares_Bytes_Exactly;

#[path = "Cases/Write_Effect_Dry_Run_Compares_Without_Writing.rs"]
pub mod Write_Effect_Dry_Run_Compares_Without_Writing;

#[path = "Cases/Write_Effect_Repairs_Tampered_Output_Through_Skip_Cache.rs"]
pub mod Write_Effect_Repairs_Tampered_Output_Through_Skip_Cache;

#[path = "Cases/Write_Effect_TypeScript_Validates_Through_Tsrs_Gate.rs"]
pub mod Write_Effect_TypeScript_Validates_Through_Tsrs_Gate;

#[path = "Cases/Write_Effect_Writes_Through_Eliminate_And_Reports_Change.rs"]
pub mod Write_Effect_Writes_Through_Eliminate_And_Reports_Change;
