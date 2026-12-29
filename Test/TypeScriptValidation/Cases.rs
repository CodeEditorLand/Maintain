//! # Test::TypeScriptValidation::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Artifact_Verify_Uses_Tsrs_Gate`,
//!   `Directory_Output_Ts_Files_Are_Gated`,
//!   `Eliminated_Fn_TypeChecks_Generated_Output`,
//!   `Machine_Module_TypeChecks_Rendered_Module`,
//!   `Machine_Render_Skips_Type_Check`,
//!   `Machine_Run_TypeChecks_Rendered_Output`,
//!   `Table_Validate_TypeChecks_Emitted_Text`,
//!   `Validate_Gate_Accepts_Valid_And_Refuses_Type_Error`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/Artifact_Verify_Uses_Tsrs_Gate.rs"]
pub mod Artifact_Verify_Uses_Tsrs_Gate;

#[path = "Cases/Directory_Output_Ts_Files_Are_Gated.rs"]
pub mod Directory_Output_Ts_Files_Are_Gated;

#[path = "Cases/Eliminated_Fn_TypeChecks_Generated_Output.rs"]
pub mod Eliminated_Fn_TypeChecks_Generated_Output;

#[path = "Cases/Machine_Module_TypeChecks_Rendered_Module.rs"]
pub mod Machine_Module_TypeChecks_Rendered_Module;

#[path = "Cases/Machine_Render_Skips_Type_Check.rs"]
pub mod Machine_Render_Skips_Type_Check;

#[path = "Cases/Machine_Run_TypeChecks_Rendered_Output.rs"]
pub mod Machine_Run_TypeChecks_Rendered_Output;

#[path = "Cases/Table_Validate_TypeChecks_Emitted_Text.rs"]
pub mod Table_Validate_TypeChecks_Emitted_Text;

#[path = "Cases/Validate_Gate_Accepts_Valid_And_Refuses_Type_Error.rs"]
pub mod Validate_Gate_Accepts_Valid_And_Refuses_Type_Error;
