//! # CodegenServices::Services::Record::Manifest::Row::Dialog: the authored Services dialog rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored file-dialog or message-dialog
//!   `Services.d.ts` row verbatim; `Manifest::Fn::Fn` assembles every row in
//!   authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Dialog` declares its children and owns no definition of its
//! own.

pub mod CelDialogServiceLike;

pub mod CelFileDialogServiceLike;
