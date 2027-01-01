//! # CodegenSync::Sync::Vocabulary::Discard: the discard vocabulary from DeriveDiscard::Discard
//!
//! ## Contract
//!
//! - `Fn::Fn(LandRoot:&Path) -> Type<Artefact::SyncArtefact>`: walk the Mountain
//!   handler tree, read every intentional null acknowledgement through
//!   `DeriveDiscard::Discard::Extract::Fn::Fn`, sort the rows by (Reason, File) and
//!   render the typed Rust `DiscardVocabulary.rs` table.
//! - `MUST` derive the rows from `DeriveDiscard::Discard::Extract::Fn::Fn`, never from
//!   a regex over the file text (mechanism: the one extract call).
//! - `MUST` sort by `Reason` then `File` so the output is independent of walk
//!   order (mechanism: `sort_by`).
//! - `MUST` fail on an unreadable file (mechanism: `Read::Fn`).
//! - `MUST NOT` write; the caller owns the dry-run and write decision
//!   (mechanism: returns an `Artefact`).
//!
//! ## Limits
//!
//! - Recognises only `Discard::Ack::Fn(Reason::DiscardReasonRow::New("..."))` and
//!   `Discard::Ack::Fn(Reason::New("..."))` call sites, including those inside
//!   macro token streams; a reason built from a constant or a `format!` yields
//!   no row.
//! - Does not verify the router dispatches the command that reaches an
//!   acknowledgement.
//!
//! Because: the vocabulary is a projection of one derived fact family, so the
//! build can derive it instead of a human running a scan.
//!
//! Schema index: `Discard` declares its children and owns no definition of its
//! own.

pub mod Constants;

pub mod Fn;

mod Render;
