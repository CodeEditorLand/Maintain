//! # DeriveChannel::Stub: the channel stub table read as data
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extract` (the constant reader) and `Project`
//!   (the row record).
//! - `MUST` the `Const` constant in `Common/.../IPC/ChannelStub/Table.rs` be
//!   the single authority for the declared stubs: `Extract` reads the
//!   initialiser and consumers render from the rows (mechanism:
//!   `Extract::Fn::Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Extract` owns the parse and
//!   `Project` owns the record.
//!
//! Schema index: `Stub` declares the extraction and its record.

#[path = "Stub/Extract.rs"]
pub mod Extract;

#[path = "Stub/Project.rs"]
pub mod Project;
