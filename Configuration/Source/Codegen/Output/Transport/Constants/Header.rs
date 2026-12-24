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
//! - `Entries()` returns every generated `Common::Transport::Manifest::Entry::Entry`
//!   row, in declaration order: IPC channels, handler-only routes, Sky events,
//!   reverse routes and Water RPC dispatches.
//! - `Channels()` returns every generated `Common::Transport::Manifest::Entry::Channel`
//!   row: IPC prefix channels, the reverse duplex channel and the ExtHostRPC
//!   shape channels.
//! - `CLASSIFIED` lists every source row that is not a manifest row, with its
//!   source and reason.
//! - `ENTRY_COUNT`, `CHANNEL_COUNT` and `CLASSIFIED_COUNT` are the row counts.
//! - `Catalog()` returns the validated `Common::Transport::Manifest::Lookup::Catalog`.
//! - `MUST NOT` be edited by hand: `Maintain Codegen Transport` writes this file.
//!
//! ## Limits
//!
//! - The entries and channels are functions, not consts: `Entry::Transports`,
//!   `Channel::Methods` and `Channel::Events` are owned vectors and cannot be
//!   built in a const initialiser.
//! - A row is a declaration; nothing here dispatches, encodes or selects a
//!   wire at run time.
//!
//! Schema index: this file declares the generated transport manifest tables.
"#;
