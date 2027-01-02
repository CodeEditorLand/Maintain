//! # FeatureCore::Registry::Feature: feature rows and lookups
//!
//! ## Contract
//!
//! - `Table::List::Const`: every declared feature, once.
//! - `Features::Fn`: the feature table accessor.
//! - `Find::Fn` / `Find_Of::Fn`: feature lookup by ID or owner + ID.
//!
//! ## Limits
//!
//! - Pure data and lookups; `FeatureCore::Validate` owns invariant decisions.
//!
//! Schema index: this file declares its children and holds no definition of its own.

pub mod Features;

pub mod Find;

pub mod Find_Of;

pub mod Table;
