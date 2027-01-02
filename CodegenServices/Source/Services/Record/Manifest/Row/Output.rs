//! # CodegenServices::Services::Record::Manifest::Row::Output: the authored Services output rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored output channel, output service or
//!   output channel registry `Services.d.ts` row verbatim; `Manifest::Fn::Fn`
//!   assembles every row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Output` declares its children and owns no definition of its
//! own.

pub mod CelOutputChannelLike;

pub mod CelOutputChannelRegistryLike;

pub mod CelOutputServiceLike;
