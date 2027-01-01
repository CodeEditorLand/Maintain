//! # Intake: the typed exchange between an Element build and Maintain
//!
//! ## Contract
//!
//! - `Codec::Hash::Fn(Bytes:&[u8]) -> String`: lowercase hex SHA-256 of
//!   `Bytes`, delegated to `Hosted::Digest::Bytes::Fn`.
//! - `Codec::Seal::Fn<T:Serialize>(Record:&T) -> Result<String>`: SHA-256 of
//!   the record's JSON bytes; refuses a serialization failure.
//! - `Record::Context::RecordContextRow::Cargo() -> Result<Self>`: the build
//!   context from Cargo environment variables.
//! - `Record::Client::RecordClient::Cargo() -> Result<Option<Self>>`: read the
//!   exchange configuration; `Ok(None)` when `LAND_QUERY_MODE=Frozen`.
//! - `Record::Client::RecordClient::Call(&self, Request:&Request) ->
//!   Result<Reply>`: spawn the Maintain tool's `Exchange` subcommand, send one
//!   JSON request on stdin and parse one JSON reply.
//! - `Record::Client::RecordClient::ReadRequire(Path:&Path) -> Result<String>`:
//!   read and watch a `Require` document.
//! - `Record::Client::RecordClient::RecordPath(&self, Scope:&str,
//!   Identity:&str) -> Result<PathBuf>`: the path of one content-addressed
//!   record.
//! - `File::WriteIfChanged::Fn(Path:&Path, Bytes:&[u8]) -> Result<()>`:
//!   atomically write bytes unless the file already holds them.
//! - `File::GeneratorSource::Fn(Root:&Path) -> Result<String>`: digest of every
//!   file under `Cargo.toml` and `Configuration/Source/`.
//! - `MUST` refuse a missing configuration variable in `Development` mode, a
//!   relative path for the tool, Editor root or knowledge store, a revision
//!   that is not a full 40-character commit ID, a request or reply above
//!   `Contract::Limit::Const`, a `Require` above
//!   `Contract::RequireLimit::Const`, a generator source symlink or non-UTF-8
//!   path, and a record scope outside `Map`/`Plan`/`Export` or an identity not
//!   64 lowercase hex characters (mechanism: `Result` `Err` checks in
//!   `Record::Client::RecordClient::Cargo`, `Call`, `ReadRequire`, `RecordPath`
//!   and `File::GeneratorSource::Fn`).
//! - `MUST` emit `cargo:rerun-if-changed` for every tracked environment
//!   variable, watched file and directory it reads (mechanism:
//!   `Compositional::Build::Build::BuildBuild::Emit_Watch_Env` and
//!   `Emit_Watch`).
//!
//! ## Limits
//!
//! - Does not set a subprocess timeout; a hung host blocks the build.
//! - The protocol is one-shot JSON over stdin/stdout, with no streaming and no
//!   length prefix; this client enforces `Contract::Limit::Const` on request
//!   and reply.
//! - Does not verify a reply's identity against the bytes it names; callers
//!   check that.
//! - `Contract::ArtifactLimit::Const` is declared here but not enforced by this
//!   client.
//!
//! Crate root: `Library.rs` declares the category routers; `Contract` owns the
//! protocol constants and result alias, `Codec` the digest helpers, `Record`
//! the exchange wire types and `Client`, `File` the file helpers and `Feature`
//! the mechanism graph.
//!
//! Implementation detail: `File::Read::Fn` is used by
//! `Record::Context::RecordContextRow::Cargo`; `File::Absolute::Fn` is used by
//! `Record::Client::RecordClient::Cargo`; `File::Walk::Fn` is used by
//! `File::GeneratorSource::Fn`.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

pub mod Codec;

pub mod Contract;

pub mod Feature;

pub mod File;

/// The parser tree and the dispatch.
pub mod CLI;

pub mod Record;
