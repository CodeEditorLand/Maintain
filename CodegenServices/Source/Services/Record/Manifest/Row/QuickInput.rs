//! # CodegenServices::Services::Record::Manifest::Row::QuickInput: the authored Services quick-input rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored input box, quick pick, button or
//!   options `Services.d.ts` row verbatim; `Manifest::Fn::Fn` assembles every
//!   row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `QuickInput` declares its children and owns no definition of
//! its own.

pub mod InputBoxLike;

pub mod InputBoxOptions;

pub mod QuickInputButtonLike;

pub mod QuickPickItemLike;

pub mod QuickPickLike;

pub mod QuickPickOptions;
