//! # Knowledge: the records a construction can be rebuilt from
//!
//! ## Contract
//!
//! - `MUST` expose the bounded context's child modules and hold no definition
//!   here (mechanism: module declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Database`, `Export`, `Identity`,
//!   `Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Round`,
//!   `Placement`, `Pages`, `Workaround`, `ReadOnly`, `Reader`, `Reconcile`,
//!   `Record` and `Scope` own the records and operations.
//!
//! ## Categories
//!
//! - `Store` groups `Database`, `Export`, `Identity`, `ReadOnly`, `Reader`,
//!   `Reconcile`, `Record` and `Scope`.
//! - `Flow` groups `Ask`, `Claim`, `Dispatch`, `Duplicate`, `Ingest` and
//!   `Publish`.
//! - `Cycle` groups `Round`, `Placement`, `Pages` and `Workaround`.
//!
//! All three categories are public and re-exported at this root, so every
//! original path (`Knowledge::<Child>`) remains valid.
//!
//! Schema index: `Knowledge` declares the context's category routers.

pub mod Store;

pub mod Flow;

pub mod Cycle;

pub use Store::*;

pub use Flow::*;

pub use Cycle::*;
