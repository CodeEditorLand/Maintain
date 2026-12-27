//! # Gate::Check::Surface::Internal: Internal category router
//!
//! ## Contract
//!
//! - Declares the `Internal` children of `Gate::Check::Surface`:
//!   `Mountain_Source_Generated_Check`, `Gate_Files`, `Water_Emit_Check`,
//!   `Water_Check`, `Water_Binary`, `Codegen_Check`,
//!   `Implementation_State_Check`, `Fixture_Environment`, `Factory_Local`,
//!   `Template_Check`, `Profile_Matrix_Check`, `Knowledge_Dce_Services_Check`,
//!   `Knowledge_Dce_Profile_Check`, `Knowledge_Dce_Route_Check`; each is read
//!   from `Surface/<Child>.rs`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

#[path = "Mountain_Source_Generated_Check.rs"]
pub(in crate::Gate) mod Mountain_Source_Generated_Check;

#[path = "Gate_Files.rs"]
pub(in crate::Gate) mod Gate_Files;

#[path = "Water_Emit_Check.rs"]
pub(in crate::Gate) mod Water_Emit_Check;

#[path = "Water_Check.rs"]
pub(in crate::Gate) mod Water_Check;

#[path = "Water_Binary.rs"]
pub(in crate::Gate) mod Water_Binary;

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

#[path = "Knowledge_Dce_Services_Check.rs"]
pub(in crate::Gate) mod Knowledge_Dce_Services_Check;

#[path = "Knowledge_Dce_Profile_Check.rs"]
pub(in crate::Gate) mod Knowledge_Dce_Profile_Check;

#[path = "Knowledge_Dce_Route_Check.rs"]
pub(in crate::Gate) mod Knowledge_Dce_Route_Check;

#[path = "Contribution_Graph_Check.rs"]
pub(in crate::Gate) mod Contribution_Graph_Check;
