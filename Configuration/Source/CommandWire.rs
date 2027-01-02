//! # CommandWire: typed Rust command-wire projection derived from canonical rows
//!
//! ## Contract
//!
//! - `Facts` reads the canonical authored inputs: the Common channel table
//!   (`DefineChannels!`), the Reactor descriptor rows, the Store vocabulary and
//!   the two typed command enums (`IPC/CommandRuntime/Command/File.rs` and
//!   `IPC/CommandRuntime/Command/Domain.rs`). Every enum variant's doc comment
//!   names its canonical wire in backticks; that is the typed variant's wire
//!   fact.
//! - `Compute` derives the descriptor rows through the existing
//!   `Derivation::ReactorDescriptors::Derive_All::Fn` implementation (the single
//!   wire/lane/capability derivation), then joins every row with the typed
//!   command variant documented for that wire. A descriptor row without a typed
//!   variant, a typed variant without a descriptor row, a duplicate documented
//!   wire or a non-ascending wire is a check error.
//! - `Render` emits one deterministic Rust module
//!   (`Element/Mountain/Configuration/Generated/IPC/CommandWire.rs`) holding:
//!   the serde wire enums `FileCommand` and `DomainCommand` (`#[serde(rename =
//!   "<wire>")]` per unit variant), their `ALL`/`COUNT`/`As_Str`/`From_Str`
//!   accessors, the `(variant, channel, wire)` row tables, compile-time `const
//!   _: () = assert!(Valid(...));` ordering/uniqueness checks, and the
//!   generated `wire()` inherent impls for both decoded command enums.
//! - `Derive::Domain` is the `Hosted::Derivation::Domain` adapter
//!   (`Maintain.CommandWire`, version `command-wire/1`) with canonical
//!   `Land.Certificate/1` provenance (`CheckedIn`), registered in
//!   `Derivation::Catalog` and gated by `CommandWireCheck`.
//!
//! ## Limits
//!
//! - Wire metadata only: argument decoding, defaults and handler dispatch stay
//!   with the typed `CommandRuntime` command decoders and the handlers.
//! - The typed request payload fields of each command are not derived here;
//!   only the wire enum, the row tables and the `wire()` dispatch are.
//! - The generated module is a projection of authored Rust; it is never parsed
//!   back by the derivation.

pub mod Compute;

pub mod Derive;

pub mod Facts;

pub mod Gate;

pub mod Model;

pub mod Render;
