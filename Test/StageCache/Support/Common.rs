//! # Test::StageCache::Support::Common: shared stage record and output helpers
//!
//! ## Contract
//!
//! - `Schema index`: declares `Scratch_Temp`, `Store_Path`, `Modified`, `Assert_Stage`, `Object_Of`, `Remove_Output_Object`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Common/Scratch_Temp.rs"]
pub mod Scratch_Temp;

#[path = "Common/Store_Path.rs"]
pub mod Store_Path;

#[path = "Common/Modified.rs"]
pub mod Modified;

#[path = "Common/Assert_Stage.rs"]
pub mod Assert_Stage;

#[path = "Common/Object_Of.rs"]
pub mod Object_Of;

#[path = "Common/Remove_Output_Object.rs"]
pub mod Remove_Output_Object;
