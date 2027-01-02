//! # CodegenServices::Services::Record::Manifest::Row::Editor: the authored Services editor rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored editor service, editor groups or
//!   editor group `Services.d.ts` row verbatim; `Manifest::Fn::Fn` assembles
//!   every row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Editor` declares its children and owns no definition of its
//! own.

pub mod CelEditorGroupLike;

pub mod CelEditorGroupsServiceLike;

pub mod CelEditorServiceLike;
