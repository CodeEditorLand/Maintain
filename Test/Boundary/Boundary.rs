//! # Test::Boundary::Boundary: Boundary cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `All_Elements_Declare_Boundary`, `Element_Boundary_Refuses_All_New_Violations`, `Listed_Elements_Share_Boundary_Coverage`, `Maintain_Boundary_Passes`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod All_Elements_Declare_Boundary;

pub mod Element_Boundary_Refuses_All_New_Violations;

pub mod Listed_Elements_Share_Boundary_Coverage;

pub mod Maintain_Boundary_Passes;
