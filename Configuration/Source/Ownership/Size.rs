//! # Ownership::Size: generated artifact, manifest, bundle, package, database and cache size budgets
//!
//! ## Contract
//!
//! - `Contract`: schema tags, the typed ratchet baseline path, the explicit
//!   accept command and the portable relative tolerance policy in basis points.
//! - `Model`: `Category`, `Entry`, `Baseline_Entry`, `Baseline`, `Finding` and
//!   `Report` rows. Categories are generated Rust tables, generated TypeScript
//!   tables, manifests, bundles, packages, databases and shared cache outputs.
//! - `Collect::Report`: derives the measured inventory from existing owners
//!   only: `Ownership::Collect` artifact rows (grouped by producer for
//!   generated categories, by path for databases), `WorkspaceTopology::Collect`
//!   authored manifests, `Validate::Check::Bundle_DCE::Default_Directories`
//!   bundle outputs, `Build::Driver::CLI::Size::Size::Parts` package parts,
//!   `Common::Profile::Layout::Build::StoreFile` and the shared
//!   content-addressed cache root (`Hosted::Cache::Shared::Root`). No
//!   hand-maintained artifact list.
//! - `Baseline`: typed shrink-only ratchet projection compiled from
//!   `Contract::Baseline_Relative`; written only by the explicit `Ownership
//!   --AcceptSizeBaseline` command, never by `Machine::Emit`.
//! - `Allowance`: authored typed explanations for intentional growth; every row
//!   carries a relative maximum, a non-empty reason and a future ISO expiry.
//! - `Check`: compares measured bytes against the baseline through
//!   `Hosted::Stage::Budget::Evaluate` with category-relative tolerances; an
//!   unexplained regression or a missing/expired explanation fails.
//! - `Render`: deterministic typed baseline projection and human-readable
//!   report text.
//!
//! ## Limits
//!
//! - Measurement reads file metadata and directory bytes only; it never runs a
//!   generator, build, bundle or cache mutation and never writes `Target`.
//! - Build outputs (bundles, packages, databases, shared caches) exist only
//!   after a build; absent outputs are skipped and new entries are additive
//!   until the explicit baseline accept records them.
//! - Baseline acceptance compiles into the crate on the next build, like
//!   `FeatureConformance::Baseline`.
//! - Sizes are raw on-disk bytes owned by the artifact/bundle/package/store
//!   owners; generated artifacts are deterministic, build outputs are compared
//!   relatively against the accepted baseline rather than host-specific caps.
//!
//! Because: generated tables and manifests had no growth ratchet, so size
//! regressions could land silently while compaction work was in flight.

pub mod Allowance;

pub mod Baseline;

pub mod Check;

pub mod Collect;

pub mod Contract;

pub mod Model;

pub mod Render;

#[cfg(test)]
mod Tests;
