//! # Scenario::Conformance::Observe: typed JSON observation access and value helpers
//!
//! ## Contract
//!
//! - `Named_Observation::Fn`: resolve one named observation from the map,
//!   falling back to a nested `actual` observation; a missing name is an
//!   `Err` message, never a silent pass.
//! - `JSON`: `Text_At`, `Number_At`, `Bool_At` and `Array_At`
//!   read one typed value at a JSON key, returning the empty/default value when
//!   absent or mistyped.
//! - `Text`: `Normalize_Whitespace`, `Normalize_Path`,
//!   `Count_Occurrences` and `Basename` normalize or measure one
//!   text value.
//! - `Collection`: `Distinct_Count` and `Duplicate_Values` count
//!   unique and repeated string values.
//! - `SCM`: `SCM_Row_State` classifies one SCM DOM row and
//!   `Porcelain_Entry` finds one porcelain entry by path.
//! - `Ledger`: `Ledger_Entry_Matches` and `Ledger_Count` filter
//!   and count effect/execution ledger entries.
//!
//! ## Limits
//!
//! - Read-only helpers; they never mutate observations and never read files,
//!   sockets or processes.

pub mod Collection;

pub mod JSON;

pub mod Ledger;

pub mod Named_Observation;

pub mod SCM;

pub mod Text;
