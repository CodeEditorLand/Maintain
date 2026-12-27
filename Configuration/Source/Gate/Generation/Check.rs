//! # Gate::Generation::Check: Check category
//!
//! ## Contract
//!
//! - Category router: declares the leaves of `Check`.
//!
//! ## Limits
//!
//! - Declaration file; the leaves own the behavior.

pub(in crate::Gate) mod Generation_Registry_Check;

pub(in crate::Gate) mod Generation_Collision_Check;

pub(in crate::Gate) mod Generation_Splice_Check;

pub(in crate::Gate) mod Generation_Provenance_Check;

pub(in crate::Gate) mod Generation_Provenance_Freshness_Check;

pub(in crate::Gate) mod TypeScript_Validity_Check;

pub(in crate::Gate) mod Generation_Path_Spelling_Ok;
