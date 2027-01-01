//! # Query::Demand: one upstream-authoritative development query
//!
//! ## Contract
//!
//! - `Session::DemandSession::Open(Editor, Revision) ->
//!   Result::ContractResultType<Self>`: opens the pinned upstream repository;
//!   nothing is read from the tree until a demand asks.
//! - `Session::DemandSession::Read(&self, Locator) ->
//!   Result::ContractResultType<String>`: reads one pinned blob under `src/`
//!   ending in `.ts`.
//! - `Session::DemandSession::Evaluate(&self, Request, Name) ->
//!   Result::ContractResultType<Reply>`: answers one named demand by lowering
//!   its type and its class import closure (named, default, namespace and
//!   re-exported) through `DeriveEditor::Editor::Extract::Projection::Fn::Fn`
//!   inside a tracked Salsa function.
//! - `Load::Fn(Path) -> Result::ContractResultType<Request>`: reads a `Require`
//!   TOML document from disk.
//! - `MUST` run lowering inside a tracked Salsa function so a second demand
//!   over the same source does not re-extract it (mechanism:
//!   `#[salsa::tracked]` `Evaluation::Lower::Fn` and
//!   `Evaluation::SourceInput::EvaluationSourceInput`).
//! - `MUST` reply with status `Candidate` (mechanism:
//!   `Contract::Reply::ContractReply` construction).
//! - Refuses a revision that is not a full 40-hex commit ID or is absent from
//!   the repository, a locator outside `src/`, containing `..`, a backslash, a
//!   colon, an empty segment or not ending in `.ts`, a non-ordinary blob, a
//!   blob above 8 MB, an import closure above 64 modules, and a missing,
//!   ambiguous, inherited or unlowered required type or member (mechanism:
//!   `match` and `Result`).
//! - Refuses an unsupported Require version, missing Element, unknown demand,
//!   or a demand whose family, source or representation this pilot does not
//!   implement (mechanism: `match` and `Result`).
//!
//! ## Limits
//!
//! - Resolves exported classes and enums through relative imports and bare
//!   specifiers that name an existing pinned blob below `src/`; an external
//!   package, an imported interface, constant or function, and a local alias
//!   that renames a type are skipped. A cycle is broken at the first active
//!   module for ordering while back-edge names are still merged into the active
//!   module's dependency.
//! - Does not qualify the lowering; the reply's status is `Candidate`.
//! - Does not accept a revision from the Element's own query; the root and pin
//!   come from trusted construction configuration.
//!
//! Because: an Element should store the question it needs answered, not a
//! second implementation of how to answer it.
//!
//! Cohesive mechanism: `Contract::{Request,Demand,Reply,Result}`,
//! `Session::DemandSession`, `Load::Fn` and the `Evaluation` internals form one
//! upstream-demand evaluation; splitting the stored schema from the session
//! that answers it would separate one contract.
//!
//! Implementation detail: `Evaluation::{Dependency,Locate,Lower,SourceInput,
//! Lowered,Refused}` are private to the session; filesystem and Git I/O happen
//! outside the tracked functions, and the interned input is created once per
//! (scope, type) pair.
//!
//! Schema index: `Demand` declares its contract, evaluation, session and load
//! children.

pub mod Contract;

pub mod Evaluation;

pub mod Load;

pub mod Session;
