//! # Knowledge::Ask: what an Element is given when it polls the store
//!
//! ## Contract
//!
//! - `Fn::Fn(Store, Element) -> Result<Vec<Record::Artefact::RecordArtefact>,
//!   String>`: reads every published artefact, or only one Element's, through
//!   `Store::Runtime::Ask::Fn` and `Store::Inventory::Query::Artefact::All`.
//! - `One::Fn(Store, Element, Kind) -> Result<Record::Artefact::RecordArtefact,
//!   String>`: returns one artefact by element and kind through the keyed
//!   `Store::Runtime::Ask::One::Fn`, or an error naming the missing pair.
//! - `MUST` read only; neither function writes to the store.
//! - Refuses an absent or unreadable store and a malformed record (mechanism:
//!   `Result<_, String>` from `Store::Runtime::Ask::Fn`,
//!   `Store::Runtime::Ask::One::Fn`, or the query).
//! - Refuses a missing `Element`/`Kind` pair in `One::Fn` (mechanism:
//!   `Result<_, String>`).
//!
//! ## Limits
//!
//! - Does not verify an artefact's bytes against its recorded digest; it
//!   returns the store row.
//! - `Row::Fn` sets `Round` to `0` and the record's `Schema` to
//!   `Record::Artefact::Schema::Const`; it does not preserve a stored round.
//!
//! Implementation detail: `Row` is used by `Fn` and `One` alone.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Ask/Fn.rs"]
pub mod Fn;

#[path = "Ask/One.rs"]
pub mod One;

#[path = "Ask/Row.rs"]
pub mod Row;
