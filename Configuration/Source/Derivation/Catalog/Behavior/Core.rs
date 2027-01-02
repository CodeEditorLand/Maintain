//! # Derivation::Catalog::Behavior::Core: Core catalog behavior adapters
//!
//! ## Contract
//!
//! - Declares the behavior rows in this category; each leaf owns one adapter row.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod FactKeys;

pub mod KnowledgeDCE;

pub mod ServiceGraph;

pub mod FeatureMatrix;

pub mod FeatureCore;

pub mod FeatureConformance;

pub mod FeatureCoverage;
