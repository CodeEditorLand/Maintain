//! # FeatureCore::Registry::Tier: tier/flag Cargo feature rows, mapping and row model
//!
//! ## Contract
//!
//! - `Table::Const`: the tier/flag to Cargo feature mapping rows.
//! - `Feature_Rows::Fn` / `Feature_Of::Fn`: the mapping accessor and the resolved-environment lookup.
//! - `TierFeatureRow::{Struct, Kind, Type, Validate::Fn, As_Container}`: the typed row and its Container projection.
//!
//! ## Limits
//!
//! - Pure data and lookups; `Resolve` owns environment resolution.
//!
//! Schema index: this file declares its children and holds no definition of its own.

pub mod Feature_Of;

pub mod Feature_Rows;

pub mod Table;

pub mod TierFeatureRow;
