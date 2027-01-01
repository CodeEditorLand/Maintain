//! # Reconcile: plan against receipt, and the difference is the work
//!
//! ## Contract
//!
//! - `Delta::ReconcileDelta { Missing, Extra, Changed }`: the three ways a
//!   receipt can differ from a plan.
//! - `Delta::Empty::Fn(&Struct) -> bool`: true when all three lists are empty.
//! - `Fn::Fn(PlanPath, ReceiptPath) -> Result<Delta::ReconcileDelta,
//!   Fault::ReconcileFaultEnum>`: compares the plan's selection with the
//!   receipt's observation; `Missing` is selected but not observed, `Extra` is
//!   observed but not selected, `Changed` is selected and observed with a
//!   different non-empty digest.
//! - `MUST NOT` treat an empty expected digest as a match or a change
//!   (mechanism: `!Digest.is_empty()` guard in `Fn::Fn`).
//! - Refuses a receipt whose `Variant` differs from the plan's (mechanism:
//!   `Fault::ReconcileFaultEnum::Variant`), and an unreadable plan or receipt
//!   (mechanism: `Fault::ReconcileFaultEnum::Plan` /
//!   `Fault::ReconcileFaultEnum::Receipt`).
//!
//! ## Limits
//!
//! - Does not sort `Missing`, `Extra` or `Changed` beyond map iteration order.
//! - Does not read files other than the plan and the receipt.
//!
//! Because: the delta becomes the next requirement, closing the plan/receipt
//! loop.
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

pub mod Delta;

pub mod Fault;

pub mod Fn;
