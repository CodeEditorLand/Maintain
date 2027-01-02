//! # Gate::Check::Surface::Internal: Internal category router
//!
//! ## Contract
//!
//! - Declares the `Internal` children of `Gate::Check::Surface`:
//!   `Mountain_Source_Generated_Check`, `Gate_Files`, `Codegen_Check`,
//!   `Implementation_State_Check`, `Fixture_Environment`, `Factory_Local`,
//!   `Template_Check`, `Profile_Matrix_Check`, `Variant_Coverage_Check`,
//!   `Knowledge_DCE_Services_Check`, `Knowledge_DCE_Profile_Check`,
//!   `Knowledge_DCE_Route_Check`, `Structural_Integrity_Check`; each is read
//!   from `Surface/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Mountain_Source_Generated_Check.rs"]
pub(in crate::Gate) mod Mountain_Source_Generated_Check;

#[path = "Gate_Files.rs"]
pub(in crate::Gate) mod Gate_Files;

#[path = "Codegen_Check.rs"]
pub(in crate::Gate) mod Codegen_Check;

#[path = "Implementation_State_Check.rs"]
pub(in crate::Gate) mod Implementation_State_Check;

#[path = "Fixture_Environment.rs"]
pub(in crate::Gate) mod Fixture_Environment;

#[path = "Factory_Local.rs"]
pub(in crate::Gate) mod Factory_Local;

#[path = "Template_Check.rs"]
pub(in crate::Gate) mod Template_Check;

#[path = "Profile_Matrix_Check.rs"]
pub(in crate::Gate) mod Profile_Matrix_Check;

#[path = "Variant_Coverage_Check.rs"]
pub(in crate::Gate) mod Variant_Coverage_Check;

#[path = "Knowledge_DCE_Services_Check.rs"]
pub(in crate::Gate) mod Knowledge_DCE_Services_Check;

#[path = "Knowledge_DCE_Profile_Check.rs"]
pub(in crate::Gate) mod Knowledge_DCE_Profile_Check;

#[path = "Knowledge_DCE_Route_Check.rs"]
pub(in crate::Gate) mod Knowledge_DCE_Route_Check;

#[path = "Contribution_Graph_Check.rs"]
pub(in crate::Gate) mod Contribution_Graph_Check;

#[path = "Self_Solution_Check.rs"]
pub(in crate::Gate) mod Self_Solution_Check;

#[path = "Structural_Integrity_Check.rs"]
pub(in crate::Gate) mod Structural_Integrity_Check;
