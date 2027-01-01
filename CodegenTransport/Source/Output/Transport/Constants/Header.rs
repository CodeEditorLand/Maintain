//! # CodegenTransport::Output::Transport::Constants::Header: the generated Rust manifest module documentation
//!
//! ## Contract
//!
//! - `Const`: the Rust manifest module documentation prefixed to the generated
//!   `Manifest.rs`.

/// The Rust manifest module documentation.
pub const Const: &str = r#"//! # Generated::Transport::Manifest: the generated transport manifest rows
//!
//! ## Contract
//!
//! - `ENTRY_COLUMNS` and `CHANNEL_COLUMNS` are the packed column tables over
//!   `Common::Transport::Manifest::Entry::Compact::Columns`: one shared
//!   `Strings` pool across both tables with `u16` string indices, Copy
//!   vocabulary enums and flat index lists for `Transports`, `Methods` and
//!   `Events`.
//! - `EntryRow` and `ChannelRow` alias the canonical
//!   `Common::Transport::Manifest::Entry::EntryRow` and `ChannelRow` Container rows
//!   (`NoticeID` plus typed Body).
//! - `Entries()` returns every generated
//!   `EntryRow` Container row, in declaration order:
//!   IPC channels, handler-only routes, Sky events, reverse routes and derived
//!   ExtHostRPC protocol dispatches, built one row at a time from
//!   `ENTRY_COLUMNS` by the Common compact builder.
//! - `Channels()` returns every generated
//!   `ChannelRow` Container row: IPC prefix channels,
//!   the reverse duplex channel and the ExtHostRPC shape channels, built one
//!   row at a time from `CHANNEL_COLUMNS` by the Common compact builder.
//! - `ENTRY_COUNT` and `CHANNEL_COUNT` are the row counts.
//! - The `use` aliases live at the end of the module; the columns never repeat
//!   the `Common::Transport::Manifest::Entry` paths.
//! - `Catalog()` returns the validated `Common::Transport::Manifest::Lookup::Catalog`.
//! - `MUST NOT` be edited by hand: `Maintain Codegen Transport` writes this file.
//!
//! ## Limits
//!
//! - The columns are static data; `Entries()` and `Channels()` still allocate
//!   the owned rows because `EntryRow.Body.Transports`, `ChannelRow.Body.Methods` and
//!   `ChannelRow.Body.Events` are owned vectors and cannot be built in a const
//!   initialiser.
//! - Source rows that are not manifest rows stay in Maintain's
//!   `DeriveTransport::Transport::Project::Model::Classified` as generation-time
//!   diagnostics; they are not compiled into this module.
//! - A row is a declaration; nothing here dispatches, encodes or selects a
//!   wire at run time.
//!
//! Schema index: this file declares the generated transport manifest tables.
"#;
