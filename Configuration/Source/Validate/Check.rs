//! # Validate::Check: the static validator modules
//!
//! ## Contract
//!
//! - Declares one module per validator; each leaf owns its checks and
//!   diagnostics, and the ordered registry lives in `Registry::Validators::Fn`.
//! - Each module exposes `pub fn Run(&::ValidateModel::Options::Struct) ->
//!   ::ValidateModel::Report::Report` and is registered in
//!   `Validate::Registry`.
//!
//! ## Limits
//!
//! - Declaration-only router; each leaf owns its checks and diagnostics.

pub mod Acronym_Naming;

pub mod Alembic_Register;

pub mod BBTree_Adoption;

pub mod Boundary_Tokens;

pub mod Bundle_DCE;

pub mod Carrier_Knowledge;

pub mod Certificate_Literals;

pub mod Connective_Match_Arms;

pub mod Container_Catalog;

pub mod Container_Measurement;

pub mod Container_Ownership;

pub mod Container_Placeholder;

pub mod Container_Scan;

pub mod Defines;

pub mod Dependency_Graph;

pub mod Dependency_Pins;

pub mod Derivations;

pub mod Doc_Links;

pub mod DTO_Contracts;

pub mod Duplicate_Guard;

pub mod Duplicate_Identity;

pub mod Environment_Registry;

pub mod Execution_Spawn;

pub mod Factory_Shape_Definition;

pub mod Fact_Derived_Keys;

pub mod Facts;

pub mod Framework_Register;

pub mod Functionality_Registry;

pub mod Generated_Projection_Freshness;

pub mod Generator_Scripts;

pub mod Hand_Defined;

pub mod Inventory_Drift;

pub mod JSON_Boundary;

pub mod Knowledge_DCE_Parity;

pub mod MainThreadPolicy;

pub mod Object_Ownership;

pub mod Ontology_Classification;

pub mod Oxc_Facade;

pub mod Port_Channel_Literals;

pub mod Provenance;

pub mod Readiness_Literals;

pub mod Reload_Lifecycle;

pub mod Rename_Migration;

pub mod Rest_CLI_Registry;

pub mod Surface_Descriptor;

pub mod Surface_Capability;

pub mod Runtime_Ts;

pub mod Self_Solution;

pub mod Session_Scope;

pub mod Shape_Exhaustiveness;

pub mod Shared_Framework;

pub mod Silent_Failure;

pub mod Stage_Descriptors;

pub mod Store_Domain_Names;

pub mod Store_Seal_Scratch;

pub mod Store_Terminal_Defaults;

pub mod Tabular_Template_Lexeme;

pub mod Tauri_Config;

pub mod Test_Applicability;

pub mod Verification_Matrix;

pub mod Whole_File_Read;
