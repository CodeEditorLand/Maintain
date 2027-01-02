//! # CodegenServices::Services::Record::Manifest::Row::QuickDiff: the authored Services quick-diff rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored quick-diff service, registration or
//!   provider-registration `Services.d.ts` row verbatim; `Manifest::Fn::Fn`
//!   assembles every row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `QuickDiff` declares its children and owns no definition of
//! its own.

pub mod CelQuickDiffProviderRegistration;

pub mod CelQuickDiffRegistration;

pub mod CelQuickDiffServiceLike;
