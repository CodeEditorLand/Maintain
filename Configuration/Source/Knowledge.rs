//! # Knowledge: the records a construction can be rebuilt from
//!
//! ## Contract
//!
//! - `MUST` expose the bounded context's child modules and hold no definition
//!   here (mechanism: module declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Identity`, `Ask`, `Claim`,
//!   `Dispatch`, `Duplicate`, `Ingest`, `Publish`, `Round`, `Placement`,
//!   `Pages`, `Workaround`, `Reader` and `Reconcile` own the records and
//!   operations. The lower database, export, read-only, record and scope
//!   owners live in the `Knowledge` crate (`::Knowledge::<Child>`).
//!
//! ## Categories
//!
//! - `Store` groups `Identity`, `Reader` and `Reconcile`.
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
