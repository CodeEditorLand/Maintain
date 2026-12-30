//! # DeriveRun::Run: one projection, end to end
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Source:&str, Out:&str, Revision:Option<&str>,
//!   Type:&str, Dependency:&[String], DryRun:bool) -> Type<()>`: resolve
//!   `Source` and `Out` against `LandRoot`, read the source, extract the named
//!   class plus its imported and declared dependencies, print the counts, notes
//!   and per-type fingerprints, and write the JSON plan file unless `DryRun` is
//!   true.
//! - `MUST` project declared and auto-discovered dependencies before the
//!   primary type (mechanism: dependency loop before the primary
//!   `Extract::Fn`).
//! - `MUST` record a slash-normalised path relative to `LandRoot` when the
//!   source is inside it, so generated plans match on every operating system
//!   (mechanism: `Record` calls `Spatial::Path::Relative_Or::Fn`).
//! - `MUST NOT` write during a dry run; the serialised plan is printed instead
//!   (mechanism: `match DryRun`).
//! - Refuses an unreadable source, a malformed `path:Type` dependency, a parse
//!   failure, a serialisation failure and a write failure (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Does not resolve a package import; only relative specifiers are followed.
//! - Does not carry dependency types the primary never names, except
//!   transitively.
//! - Does not verify the written plan against a consumer's build.
//!
//! Because: the producer must be runnable on its own, twice, with identical
//! results, and against a mutated fixture as easily as upstream.

#[path = "Run/Analyse.rs"]
pub mod Analyse;

#[path = "Run/Entry.rs"]
pub mod Entry;

#[path = "Run/Fingerprint.rs"]
pub mod Fingerprint;
