//! # Codegen::Output::Transport::Constants::Header: the generated Rust manifest module documentation
//!
//! ## Contract
//!
//! - `Const`: the Rust manifest module documentation prefixed to the generated
//!   `Manifest.rs`.

/// The Rust manifest module documentation.
pub const Const:&str = r#"//! # Generated::Transport::Manifest: the generated transport manifest rows
//!
//! ## Contract
//!
//! - `RAW_ENTRIES` and `RAW_CHANNELS` are the compact borrowed tables over
//!   `Common::Transport::Manifest::Entry::Compact`: `&'static str` references,
//!   Copy vocabulary enums and `&'static` slices for `Transports`, `Methods`
//!   and `Events`.
//! - `Entries()` returns every generated
//!   `Common::Transport::Manifest::Entry::Entry` row, in declaration order:
//!   IPC channels, handler-only routes, Sky events, reverse routes and Water
//!   RPC dispatches, built one row at a time from `RAW_ENTRIES` by the Common
//!   compact builder.
//! - `Channels()` returns every generated
//!   `Common::Transport::Manifest::Entry::Channel` row: IPC prefix channels,
//!   the reverse duplex channel and the ExtHostRPC shape channels, built one
//!   row at a time from `RAW_CHANNELS` by the Common compact builder.
//! - `CLASSIFIED` lists every source row that is not a manifest row, with its
//!   source and reason; each row is built by the const `Classified::New`
//!   constructor.
//! - `ENTRY_COUNT`, `CHANNEL_COUNT` and `CLASSIFIED_COUNT` are the row counts.
//! - The `use` aliases live at the end of the module; the compact rows never
//!   repeat the `Common::Transport::Manifest::Entry` paths.
//! - `Catalog()` returns the validated `Common::Transport::Manifest::Lookup::Catalog`.
//! - `MUST NOT` be edited by hand: `Maintain Codegen Transport` writes this file.
//!
//! ## Limits
//!
//! - The compact tables are borrowed static rows; `Entries()` and `Channels()`
//!   still allocate the owned rows because `Entry::Transports`,
//!   `Channel::Methods` and `Channel::Events` are owned vectors and cannot be
//!   built in a const initialiser.
//! - A row is a declaration; nothing here dispatches, encodes or selects a
//!   wire at run time.
//!
//! Schema index: this file declares the generated transport manifest tables.
"#;
