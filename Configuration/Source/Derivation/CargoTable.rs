//! # Derivation::CargoTable: the one typed Cargo/feature/test-target table
//!
//! ## Contract
//!
//! - `Table::Fn(Root) -> Result<Table, String>` derives one deterministic typed
//!   table for every first-party crate from the canonical workspace Cargo
//!   metadata plus `Derivation::SourceInventory::Crates` facts (the facts
//!   kernel `Cargo::Features`/`Cargo::Targets`). No consumer parses `Cargo.toml`
//!   or keeps a hand-listed feature/test-target set.
//!   - `Crate` rows are in SourceInventory crate order: Land-root-relative crate
//!     directory, then crate name.
//!   - `Feature` rows follow the manifest `[features]` declaration order;
//!     `Default` is the SourceInventory fact (`default`, or listed in `default`)
//!     and `Enables` is the quoted string items of the feature value in
//!     declaration order (so `default` enables its members and an umbrella
//!     feature enables its members, exactly as Cargo reads them).
//!   - `Target` rows are the SourceInventory `Cargo::Targets` facts (`Lib`,
//!     `Bin`, `Test`, `Bench`, `Example` with crate-relative path), sorted by
//!     kind, name and path; `Test_Targets_Of`/`Test_Targets` are the `[[test]]`
//!     target lists.
//! - Query API: `Crate`, `Features_Of`, `Feature`, `Default_Features`,
//!   `Default_Enables`, `Targets_Of`, `Test_Targets_Of`, `Test_Targets`,
//!   `Digest` (`Hosted::Digest::Parts` over the canonical rows) and `JSON`.
//! - `Generate::Fn(Root)` renders the typed plain-Rust projection included by
//!   cross-crate test targets (`Projection`), through `quote!` +
//!   `Hosted::Code::Pretty`; freshness is covered by normal `CargoTable` tests
//!   (no new gate or ratchet).
//! - `MUST` preserve Cargo semantics: declaration order and member tokens of
//!   each feature value, the `default` membership flag, closed target kinds and
//!   crate-relative forward-slash target paths; an unreadable or malformed
//!   manifest is a named `Err`, never a silently dropped row.
//!
//! ## Limits
//!
//! - Manifest facts only: dependency graphs, profiles, patches and Cargo
//!   auto-discovery heuristics beyond `SourceInventory::Cargo::Targets` stay
//!   with Cargo and the workspace topology owners.
//! - Regeneration of the generated projection is deferred to an authorized run;
//!   `SourceInventory` facts refresh through `cargo run -q -p Maintain --
//!   SourceInventory`.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Table;

pub mod Generate;

/// Land-root-relative path of the generated typed Cargo table projection.
pub const Projection: &str =
	"Element/Mountain/Test/FeatureGates/Support/CargoTable.rs";

#[cfg(test)]
mod Test;
