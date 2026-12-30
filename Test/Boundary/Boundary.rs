//! # Test::Boundary::Boundary: Boundary cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `All_Elements_Declare_Boundary`,
//!   `Boundary_Own_Rules_And_Product_Keys_Modules_Are_Allowed`,
//!   `Element_Boundary_Allows_Product_Keys_Modules_And_Refuses_Research_Keys_JSON`,
//!   `Element_Boundary_Refuses_All_New_Violations`,
//!   `Element_Declaration_Accepts_Canonical_Plane_Owner_Forms`,
//!   `Excluded_Elements_Are_Skipped`,
//!   `Facade_Rule_Allows_Barrels_And_Refuses_Cross_Plane`,
//!   `Codegen_Derive_Metadata_Stay_Canonical`,
//!   `Compile_Graph_Leaf_Crates_Stay_Below_Maintain`,
//!   `Leaf_Sources_Are_Scanned`, `Listed_Elements_Share_Boundary_Coverage`,
//!   `Maintain_Boundary_Passes`, `Workspace_Dependency_Hygiene`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Boundary/All_Elements_Declare_Boundary.rs"]
pub mod All_Elements_Declare_Boundary;

#[path = "Boundary/Codegen_Derive_Metadata_Stay_Canonical.rs"]
pub mod Codegen_Derive_Metadata_Stay_Canonical;

#[path = "Boundary/Compile_Graph_Leaf_Crates_Stay_Below_Maintain.rs"]
pub mod Compile_Graph_Leaf_Crates_Stay_Below_Maintain;

#[path = "Boundary/Boundary_Own_Rules_And_Product_Keys_Modules_Are_Allowed.rs"]
pub mod Boundary_Own_Rules_And_Product_Keys_Modules_Are_Allowed;

#[path = "Boundary/Element_Boundary_Allows_Product_Keys_Modules_And_Refuses_Research_Keys_JSON.rs"]
pub mod Element_Boundary_Allows_Product_Keys_Modules_And_Refuses_Research_Keys_JSON;

#[path = "Boundary/Element_Boundary_Refuses_All_New_Violations.rs"]
pub mod Element_Boundary_Refuses_All_New_Violations;

#[path = "Boundary/Element_Declaration_Accepts_Canonical_Plane_Owner_Forms.rs"]
pub mod Element_Declaration_Accepts_Canonical_Plane_Owner_Forms;

#[path = "Boundary/Excluded_Elements_Are_Skipped.rs"]
pub mod Excluded_Elements_Are_Skipped;

#[path = "Boundary/Facade_Rule_Allows_Barrels_And_Refuses_Cross_Plane.rs"]
pub mod Facade_Rule_Allows_Barrels_And_Refuses_Cross_Plane;

#[path = "Boundary/Leaf_Sources_Are_Scanned.rs"]
pub mod Leaf_Sources_Are_Scanned;

#[path = "Boundary/Listed_Elements_Share_Boundary_Coverage.rs"]
pub mod Listed_Elements_Share_Boundary_Coverage;

#[path = "Boundary/Maintain_Boundary_Passes.rs"]
pub mod Maintain_Boundary_Passes;

#[path = "Boundary/Workspace_Dependency_Hygiene.rs"]
pub mod Workspace_Dependency_Hygiene;
