//! # Knowledge::Export: what a generation actually produced, stored
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot, &Record::Receipt::RecordReceipt) -> Type<bool>`: writes
//!   a receipt and its metadata into `Target/Knowledge/Export/IPC.redb` under
//!   the receipt's logical identity, and returns whether the database changed.
//! - `MUST` write the metadata and receipt in one transaction through
//!   `Database::Publish`.
//! - `MUST` return `false` without writing when the same receipt bytes already
//!   exist under its key.
//! - Refuses a receipt or metadata record that cannot be serialised (mechanism:
//!   `Result` with `Enum::Refused`), and database or read errors (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not verify the artifact bytes the receipt names; it stores the
//!   receipt as given.
//! - Does not remove stale receipts or reconcile against a Plan.
//! - Metadata is fixed to derivation `Codegen::Engine::Contract` and projection
//!   `IPC`.
//!
//! Implementation detail: `Write` is used by `Fn` alone.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

#[path = "Export/Fn.rs"]
pub mod Fn;

#[path = "Export/Write.rs"]
pub mod Write;
