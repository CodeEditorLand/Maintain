//! # Ownership::Size::Contract: schema tags, baseline path and relative size budget policy
//!
//! ## Contract
//!
//! - `Schema`: report schema tag (`Land.ArtifactSize/1`).
//! - `Baseline_Schema`, `Domain`, `Version`: identity of the typed ratchet
//!   baseline projection.
//! - `Baseline_Relative`: repository-relative path of the generated typed Rust
//!   baseline projection; compiled into the owner and written only by
//!   `Accept_Command`.
//! - `Accept_Command`: the explicit command that accepts the current measured
//!   inventory as the new ratchet baseline; `Machine::Emit` never calls it.
//! - `Regen_Command`: the normal ownership regeneration command (never accepts
//!   a size baseline).
//! - `*_Tolerance_Basis_Points`: portable relative tolerances (basis points,
//!   10_000 = 100%). There are no absolute byte or machine-specific ceilings.
//! - `Generated_Tolerance_Basis_Points = 500` (5%) for generated Rust/TS
//!   tables; `Output_Tolerance_Basis_Points = 1000` (10%) for manifests,
//!   bundles and packages; `Database_Tolerance_Basis_Points = 1500` (15%) for
//!   databases and shared cache outputs.
//! - Baseline acceptance is explicit and deferred to after generated-output
//!   regeneration/compaction and after a built tree exists for
//!   bundle/package/database/cache entries (shared content-addressed cache
//!   outputs are discovered under `Hosted::Cache::Shared::Root`, never by a
//!   hand-maintained cache list). The checked-in bootstrap projection has
//!   `Present=false` and no measured bytes, so no machine-specific baseline is
//!   committed before the explicit accept.
//!
//! ## Limits
//!
//! - Constants only; no file reads, writes or environment reads.

/// Report schema tag.
pub const Schema: &str = "Land.ArtifactSize/1";

/// Typed ratchet baseline schema tag.
pub const Baseline_Schema: &str = "Land.ArtifactSizeBaseline/1";

/// Typed ratchet baseline domain id.
pub const Domain: &str = "Maintain.Ownership.Size";

/// Typed ratchet baseline version.
pub const Version: &str = "size-baseline/1";

/// Repository-relative path of the generated typed ratchet baseline projection.
pub const Baseline_Relative: &str =
	"Element/Maintain/Configuration/Ownership/SizeBaseline.rs";

/// Exact command that explicitly accepts the current measured inventory as the
/// new size ratchet baseline.
pub const Accept_Command: &str =
	"cargo run -q -p Maintain -- Ownership --AcceptSizeBaseline";

/// Normal ownership regeneration command; never accepts a size baseline.
pub const Regen_Command: &str = "cargo run -q -p Maintain -- Ownership";

/// Relative regression tolerance for generated Rust/TypeScript tables, in
/// basis points (5%).
pub const Generated_Tolerance_Basis_Points: u32 = 500;

/// Relative regression tolerance for manifests, bundles and packages, in basis
/// points (10%).
pub const Output_Tolerance_Basis_Points: u32 = 1000;

/// Relative regression tolerance for databases and shared cache outputs, in
/// basis points (15%).
pub const Database_Tolerance_Basis_Points: u32 = 1500;
