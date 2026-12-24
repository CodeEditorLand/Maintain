//! # Reconcile: plan against receipt, and the difference is the work
//!
//! ## Contract
//!
//! - `Delta::Struct { Missing, Extra, Changed }`: the three ways a receipt can
//!   differ from a plan.
//! - `Delta::Empty::Fn(&Struct) -> bool`: true when all three lists are empty.
//! - `Fn::Fn(PlanPath, ReceiptPath) -> Result<Delta::Struct, Fault::Enum>`:
//!   compares the plan's selection with the receipt's observation; `Missing` is
//!   selected but not observed, `Extra` is observed but not selected, `Changed`
//!   is selected and observed with a different non-empty digest.
//! - `MUST NOT` treat an empty expected digest as a match or a change
//!   (mechanism: `!Digest.is_empty()` guard in `Fn::Fn`).
//! - Refuses a receipt whose `Variant` differs from the plan's (mechanism:
//!   `Fault::Enum::Variant`), and an unreadable plan or receipt (mechanism:
//!   `Fault::Enum::Plan` / `Fault::Enum::Receipt`).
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

pub mod Delta;

pub mod Fault;

pub mod Fn;
