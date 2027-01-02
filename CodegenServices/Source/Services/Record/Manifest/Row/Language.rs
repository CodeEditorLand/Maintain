//! # CodegenServices::Services::Record::Manifest::Row::Language: the authored Services language-feature rows
//!
//! ## Contract
//!
//! - `Fn` in each leaf returns one authored language-feature registry,
//!   workspace symbol provider registry or language-features service
//!   `Services.d.ts` row verbatim; `Manifest::Fn::Fn` assembles every row in
//!   authored order.
//!
//! ## Limits
//!
//! - Authored rows, not a derivation; `Check::Validate::Fn` resolves their fact
//!   references against the Rest `services` and `schemas` facts.
//!
//! Schema index: `Language` declares its children and owns no definition of its
//! own.

pub mod CelLanguageFeatureRegistryLike;

pub mod CelLanguageFeaturesServiceLike;

pub mod CelWorkspaceSymbolProviderRegistryLike;
