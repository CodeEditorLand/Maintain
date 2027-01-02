//! # CLI::Run::Generate: generators, formatters and documentation handlers
//!
//! ## Contract
//!
//! - Declares the generate handlers: `Codegen`, `Derive`, `Documentation`,
//!   `Eliminate`, `Format`, `Icon`, `Implementation`, `Manual`, `Substitute`,
//!   `Template` and `TypeCheck`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration-only router; each leaf owns one
//!   `CLI::Verb::Enum` arm.

pub mod AssetTables;

pub mod Codegen;

pub mod CommandWire;

pub mod ContributionGraph;

pub mod DecisionPolicy;

pub mod Derive;

pub mod Derivations;

pub mod Documentation;

pub mod Eliminate;

pub mod Format;

pub mod FactKeys;

pub mod Facts;

pub mod FeatureCore;

pub mod FeatureConformance;

pub mod FeatureCoverage;

pub mod FeatureMatrix;

pub mod Icon;

pub mod Implementation;

pub mod KnowledgeDCE;

pub mod LanguageAssociations;

pub mod Manual;

pub mod Ownership;

pub mod Provenance;

pub mod SourceInventory;

pub mod StateAuthority;

pub mod Substitute;

pub mod Template;

pub mod TypeCheck;

pub mod WorkspaceTopology;
