//! # CodegenServices::Services::Record::Manifest::Row::Command: the authored Services command rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored command service or command registry
//!   `Services.d.ts` row verbatim; `Manifest::Fn::Fn` assembles every row in
//!   authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Command` declares its children and owns no definition of its
//! own.

pub mod CelCommandRegistryLike;

pub mod CelCommandServiceLike;
