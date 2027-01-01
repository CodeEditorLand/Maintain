//! # Receipt: what was actually observed
//!
//! ## Contract
//!
//! - `Schema::Const`: the schema identifier `Land.Receipt/0`.
//! - `Write::Fn(Path, Subject, Variant, Tree, Verdict) ->
//!   Result<Type::ReceiptReceipt, Fault::ReceiptFaultEnum>`: observes every
//!   file under `Tree` via `Verify::Replay::Collect::Fn`, hashes it, sorts by
//!   `ID`, and writes the receipt.
//! - `Observe::Fn(Path, Subject, Variant, Tree, Facts) ->
//!   Result<Type::ReceiptReceipt, Fault::ReceiptFaultEnum>`: records each
//!   service ID from `Facts` with the digest of its module, or `"absent"`,
//!   sorted by `ID`, with verdict `"observed"`.
//! - `Show::Fn(Path) -> Result<Type::ReceiptReceipt, Fault::ReceiptFaultEnum>`:
//!   reads a receipt and checks its schema.
//! - `MUST` keep the persisted key spelling `ID` for `Observed::ID` (mechanism:
//!   `#[serde(rename = "ID")]`).
//! - Refuses a receipt whose schema differs from `Schema::Const` (mechanism:
//!   `Fault::ReceiptFaultEnum::Schema` in `Show::Fn`).
//!
//! ## Limits
//!
//! - Does not decide the verdict for `Write::Fn`; the caller passes it
//!   (`Observe::Fn` records `"observed"`).
//! - Does not validate `Subject`, `Variant` or `Verdict` content.
//! - Does not walk with a different population than
//!   `Verify::Replay::Collect::Fn`.
//!
//! Because: a receipt and a verification must compare the same population of
//! files, or a difference could be an artefact of the walk.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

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

pub mod Fault;

pub mod Observe;

pub mod Observed;

pub mod Persist;

pub mod Schema;

pub mod Show;

pub mod Type;

pub mod Write;
