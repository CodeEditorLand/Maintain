//! # Build::Pipeline::Execution: run modes, stage execution loops and run
//! profiles
//!
//! ## Contract
//!
//! - Public profiles (`Run`, `Run_Full`, `Run_Stages`, `Run_Stages_Full`,
//!   deferred variants and `Run_With` seams) execute selected stages with
//!   checkpoint/resume or full bypass.
//! - Private leaves (`Run_Mode`, `Run_Stages_Mode`, `Run_Plan`, `Run_One`,
//!   `Reason`, `Execute_Stage`) implement planning, stage bodies and the shared
//!   report.
//!
//! ## Limits
//!
//! - Barrel only: no items, no `pub use` re-exports.

pub mod Run;

pub mod Run_Full;

pub mod Run_Mode;

pub mod Run_Stages;

pub mod Run_Stages_Full;

pub mod Run_Stages_Deferred;

pub mod Run_Stages_Full_Deferred;

pub mod Run_Stages_Mode;

pub mod Run_With;

pub mod Run_Full_With;

pub mod Run_Stages_With;

pub mod Run_Stages_Full_With;

pub mod Run_Plan;

pub mod Run_One;

pub mod Reason;

pub mod Execute_Stage;
