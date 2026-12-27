//! # Derive::FactKeys: derive static key tables from parsed VS Code facts
//!
//! ## Contract
//!
//! - `Compute::Fn(RepoRoot) -> Result<Artifacts, String>`: read the parsed
//!   protocol fact under `Element/Rest/Generated/Fact/` and the authored
//!   language-feature `Route.rs`, compute every derived key table, and render
//!   the generated Rust module plus its freshness certificate. It writes
//!   nothing; `Write::Fn` owns the write-if-changed file step.
//! - `ScmMethods::Fn(Protocol) -> Result<Vec<String>, String>`: the bare
//!   (`$`-stripped) methods of the `MainThreadSCM` and `MainThreadQuickDiff`
//!   protocol channels, sorted and unique. Every name comes from the protocol
//!   fact; nothing is typed by hand.
//! - `LanguageFeatureChannels::Fn(RouteSource) -> Result<Vec<String>, String>`:
//!   the `"language:*"` string literals of the language-feature `Route.rs`, in
//!   first-appearance order, comments and doc attributes ignored. The route
//!   arms are the authored source; the channel table is the projection.
//! - `Render::Fn(Scm, Language) -> String`: one Rust module with
//!   `ScmMethods::Const` and `LanguageFeatureChannels::Const`.
//! - `SHA256::Fn(Text) -> String`: hex digest used by the certificate.
//! - `MUST NOT` read any consumer file to decide a row: the facts and the
//!   authored route source are the only inputs.
//!
//! ## Limits
//!
//! - `LanguageFeatureChannels` treats every `"language:*"` string literal
//!   outside an attribute as a routed channel; a non-arm literal with that
//!   prefix would be included. The current source has none (all 71 literals are
//!   arms).
//! - A missing protocol channel is refused (`Err`), never silently skipped.
//! - Freshness is external: `Keys.certificate.json` records input and output
//!   digests, and `Check::Fn` compares a fresh render with the committed text.
//! - `syn` ignores comments, so a commented-out arm is never a channel; doc
//!   comments are attributes and are skipped explicitly.

pub mod Constants;

pub mod SHA256;

pub mod ScmMethods;

pub mod LanguageFeatureChannels;

pub mod Render;

pub mod Compute;

pub mod Write;

pub mod Check;
