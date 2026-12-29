//! # Test::Boundary::Manifest: Emit-state cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Manifest_Check_Requires_Listed_Generated_Files`,
//!   `Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree`,
//!   `Verification_Debt_Notes_Are_Recorded`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/Manifest_Check_Requires_Listed_Generated_Files.rs"]
pub mod Manifest_Check_Requires_Listed_Generated_Files;

#[path = "Manifest/Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree.rs"]
pub mod Mountain_Manifest_Is_Audited_Under_Owner_Named_Tree;

#[path = "Manifest/Verification_Debt_Notes_Are_Recorded.rs"]
pub mod Verification_Debt_Notes_Are_Recorded;
