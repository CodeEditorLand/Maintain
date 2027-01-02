//! # DeriveTransport::Transport::Project::SurfaceDescriptor::Cell: typed cell readers over a Store::Derived row
//!
//! ## Contract
//!
//! - `Text`: whether a derived row has a non-empty text column.
//! - `TextValue`: one text column of a derived row, or the empty string.
//! - `Flag`: one flag column of a derived row.
//! - `List`: one text-list column of a derived row.
//!
//! ## Limits
//!
//! - Internal to `SurfaceDescriptor`; reads only named row columns and never
//!   invents a value.

#[path = "Cell/Flag.rs"]
pub mod Flag;

#[path = "Cell/List.rs"]
pub mod List;

#[path = "Cell/Text.rs"]
pub mod Text;

#[path = "Cell/TextValue.rs"]
pub mod TextValue;
