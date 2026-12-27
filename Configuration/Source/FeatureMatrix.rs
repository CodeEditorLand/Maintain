//! # FeatureMatrix: feature/build-flag x VS Code knowledge derivation domain
//!
//! ## Contract
//!
//! - One typed derivation that joins the existing profile, capability, Cargo
//!   feature and VS Code fact sources into the matrix the build flags select:
//!   - profiles and their canonical Cargo features come from
//!     `Template::Profiles::Resolve::All` (the same derivation
//!     `Gate::Profile_Matrix_Check` and the profile generator read);
//!   - capability rows and defaults come from
//!     `Codegen::Output::Tier::Table::Capabilities`; the tier/flag -> Cargo
//!     feature rows come from `Codegen::Output::Tier::CargoFeatures`;
//!   - the Rest fact tables under `Element/Rest/Generated/Fact` supply the VS
//!     Code knowledge counts (services, channels, commands, extension points,
//!     packages, conditions, menus, keybindings, ...).
//! - `Derive::Domain` adapts the pure `Derive::Fn` to the shared
//!   `Hosted::Derivation::Domain` trait so every Element calls the same
//!   derivation machine; `Derive::Artifacts` renders the JSON matrix and its
//!   certificate under `.config/land/generated/feature-matrix/`.
//! - `Validate::Fn` owns the structural invariants (declared features,
//!   feature-gated code, Reactor umbrella, allowed capability values, fact
//!   tables) and reports the non-fatal gaps (opt-in features selected by no
//!   profile, overlay-only tier features).
//!
//! ## Limits
//!
//! - Reads authored/generated sources only; never writes outside
//!   `Derive::Artifacts` (the engine writes them).
//! - Does not replace `Gate::Profile_Matrix_Check` (buildability) or
//!   `KnowledgeDce` (tier/define/dispatch decisions); it consumes their sources
//!   and adds the feature x capability x knowledge cross-join.
//! - Per-profile knowledge slices use the reachable sides rule mirrored from
//!   `KnowledgeDce::Decide::ReachableSidesOf` (browser when the workbench is
//!   not `None`; node for a node extension host, a node shell or a
//!   server/remote workbench).

pub mod Cargo;

pub mod Contract;

pub mod Derive;

pub mod Facts;

pub mod Matrix;

pub mod Validate;
