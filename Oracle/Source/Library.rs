//! # Oracle: the declaration surface of upstream source, read from pinned text
//!
//! ## Contract
//!
//! - `Module::Parse::Fn(Text, Path, Revision) -> Result<Report, String>`: parse
//!   one source module with OXC and report its top-level declarations, members
//!   (declared plus same-file inherited), proxies, imports, exports and
//!   unresolved items.
//! - `Scan::Tree::Fn(Source) -> Corpus`: run `Module::Parse::Fn` over every
//!   module a `Source` exposes, recording skipped files and ignored extensions.
//! - `Origin::Source::OriginSourceTrait`: a pinned source of module paths and
//!   bytes, labelled with one revision.
//! - `Origin::Working::OriginWorking`: a working-tree source labelled with a
//!   caller-asserted revision.
//! - `Origin::Git::OriginGit`: a source pinned to a 40-character commit ID in a
//!   Git repository.
//! - `MUST` record `Evidence` for every declaration and member: source SHA-256,
//!   byte range, line range and span SHA-256.
//! - `MUST` return parse diagnostics instead of a partial report (mechanism:
//!   `Result`).
//! - Refuses an unsupported extension (`.vue`, etc.): `LanguageOf` returns an
//!   error (mechanism: `Result`).
//! - Refuses a top-level interface or class declared twice in one file
//!   (mechanism: `Result`).
//! - Refuses a heritage clause whose base is not declared in the same file:
//!   named in `Unresolved` (mechanism: `match`).
//! - Refuses a class `extends` expression that is not a bare identifier: named
//!   in `Unresolved` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Does not resolve imports or heritage across module boundaries; such names
//!   are listed in `Unresolved` or `Demands`.
//! - Does not infer a missing type annotation; records `Type: None`.
//! - Records a top-level `const` only when it binds an object literal.
//! - Does not report reachability: a declared operation that is never called is
//!   still declared.
//! - Does not treat a `Report` or `Corpus` as a Plan or as a qualification.
//!
//! Because: a name list is not a requirement; spans let a consumer re-read
//! and verify the claim.
//!
//! Cohesive mechanism: the report schema types, `Module::Parse::Fn`,
//! `Scan::Tree::Fn` and the `Origin::Source::OriginSourceTrait` implementations
//! form one declaration-surface mechanism; the categories separate the schema,
//! scan, origin and parse helpers.
//!
//! Schema index: `Oracle` declares the contract constants, the record schema,
//! the scan entry, the source implementations, the module parser and its
//! support helpers; each leaf owns one item.

#[macro_use]
pub mod Lexeme;

pub mod Build;

pub mod Contract;

pub mod Module;

pub mod Origin;

pub mod Record;

pub mod Scan;

pub mod Support;
