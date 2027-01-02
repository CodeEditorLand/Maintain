//! # Derivation::Catalog::Run::Core: Core run helpers
//!
//! ## Contract
//!
//! - Declares the run helpers in this category; each leaf derives one domain and returns its certificate.
//!
//! ## Limits
//!
//! - Declaration-only category router.

pub mod FactKeys;

pub mod KnowledgeDCE;

pub mod ServiceGraph;

pub mod FeatureMatrix;

pub mod FeatureCore;

pub mod FeatureCoverage;

pub mod FeatureConformance;
