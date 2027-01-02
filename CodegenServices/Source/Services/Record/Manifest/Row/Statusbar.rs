//! # CodegenServices::Services::Record::Manifest::Row::Statusbar: the authored Services statusbar rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored statusbar entry accessor or
//!   statusbar service `Services.d.ts` row verbatim; `Manifest::Fn::Fn`
//!   assembles every row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Statusbar` declares its children and owns no definition of
//! its own.

pub mod CelStatusbarEntryAccessor;

pub mod CelStatusbarServiceLike;
