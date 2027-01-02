//! # CodegenSync::Sync::Mirror: one Rust macro table rendered as a TypeScript mirror
//!
//! ## Contract
//!
//! - `Request::MirrorRequestRow`: the strings one table mirror needs: `Source`
//!   (the Rust file), `Destination` (the TypeScript mirror), `Macro` (the
//!   declaring macro), `Aliases` (the Rust-to-TypeScript spelling pairs),
//!   `Kind` (the empty-table label), `Tag` (the refusal label), `Tail` (the
//!   `satisfies` type) and `Docs` (the JSDoc module header).
//! - Declares the leaves: `Rows` (read one macro table), `Pairs` (sorted
//!   TypeScript-name/wire pairs), `Render` (render sorted pairs through
//!   `Generator::Codegen::Engine::Table::Render::Fn`), `Fn` (one complete
//!   mirror artefact) and `Name` (one variant's TS spelling).
//! - `MUST` sort the pairs by wire name, then variant, so the mirror is
//!   independent of declaration order (mechanism: `Pairs::Fn`).
//! - `MUST` read the table through the syntax-aware extractor, never a regex
//!   over the file text (mechanism: the one
//!   `DeriveChannel::Channel::Extract::Fn::Fn` call in `Rows::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Handles only a `Variant => "wire",` macro table; a mirror of another shape
//!   has its own module.
//! - Does not verify the Common `*TablesAgree` test's alias list; the test
//!   remains the cross-check.
//!
//! Because: `Channel.ts` and `SkyEvent.ts` are the same projection over two
//! tables, so the extract-render path lives once.
//!
//! Schema index: `Mirror` declares its children and owns no definition of its
//! own.

pub mod Fn;

pub mod Pairs;

pub mod Render;

pub mod Request;

pub mod Rows;
