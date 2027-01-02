//! # CodegenServices::Services::Record::Manifest::Row::Terminal: the authored Services terminal rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored terminal link provider, completion,
//!   quick-fix or profile service `Services.d.ts` row verbatim;
//!   `Manifest::Fn::Fn` assembles every row in authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Terminal` declares its children and owns no definition of its
//! own.

pub mod CelTerminalCompletionServiceLike;

pub mod CelTerminalLinkProviderServiceLike;

pub mod CelTerminalProfileServiceLike;

pub mod CelTerminalQuickFixServiceLike;
