//! # Test::Boundary::Boundary: Boundary cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `All_Elements_Declare_Boundary`,
//!   `Element_Boundary_Refuses_All_New_Violations`,
//!   `Listed_Elements_Share_Boundary_Coverage`, `Maintain_Boundary_Passes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Boundary/All_Elements_Declare_Boundary.rs"]
pub mod All_Elements_Declare_Boundary;

#[path = "Boundary/Element_Boundary_Refuses_All_New_Violations.rs"]
pub mod Element_Boundary_Refuses_All_New_Violations;

#[path = "Boundary/Listed_Elements_Share_Boundary_Coverage.rs"]
pub mod Listed_Elements_Share_Boundary_Coverage;

#[path = "Boundary/Maintain_Boundary_Passes.rs"]
pub mod Maintain_Boundary_Passes;
