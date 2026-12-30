//! # DeriveReverse::Reverse::Extract::Row: the raw `ReversePolicy.ts` row shapes.
//!
//! ## Contract
//!
//! - `KeyGroup`: one `RouteKeyGroups` entry: a reason and the keys it
//!   allowlists.
//! - `BindingRow`: one `RouteBindings` route row.
//! - `BindingGroup`: one `RouteBindings` group: a reason and the authored
//!   targets it covers.
//! - `KindRow`: one `RouteKindOverrides` route row.
//! - `KindGroup`: one `RouteKindOverrides` group: a reason and the authored
//!   kinds it covers.
//! - `LegacyGroup`: one `LegacyAliasGroups` entry.
//!
//! ## Limits
//!
//! - These are the raw deserialization shapes only;
//!   `DeriveReverse::Reverse::Extract::Fn::Fn` validates and converts them into the
//!   policy records.
//!
//! Because: the authored file groups rows under one reason, and the reader
//! flattens those groups while preserving each row's reason.

#[path = "Row/BindingGroup.rs"]
pub mod BindingGroup;

#[path = "Row/BindingRow.rs"]
pub mod BindingRow;

#[path = "Row/KeyGroup.rs"]
pub mod KeyGroup;

#[path = "Row/KindGroup.rs"]
pub mod KindGroup;

#[path = "Row/KindRow.rs"]
pub mod KindRow;

#[path = "Row/LegacyGroup.rs"]
pub mod LegacyGroup;
