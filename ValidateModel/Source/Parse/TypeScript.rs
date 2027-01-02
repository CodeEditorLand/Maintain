//! # ValidateModel::Parse::TypeScript: OXC-backed TypeScript extractors
//!
//! ## Contract
//!
//! - `Expression`: shared OXC expression predicates (identifiers, members,
//!   `JSON.stringify`, `process.env` and the shared `ReadEnvironment()` owner).
//! - `Environment`: `import.meta.env` and `process.env` extractors.
//! - `Tier`: `Tier.ts` unions, defaults and `ChannelRouteTier` mappings.
//! - `Runtime`: runtime TypeScript parse/transpile hits and `__LandTiers` reads.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

// ---------------------------------------------------------------------------
// TypeScript (OXC) extractors
// ---------------------------------------------------------------------------

pub mod Expression;
pub mod Environment;
pub mod Tier;
pub mod Runtime;
