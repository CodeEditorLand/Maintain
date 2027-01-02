//! # FeatureCore::Registry::Reactor::Umbrella_Forward: build-dependency features forwarded by the umbrella
//!
//! ## Contract
//!
//! - `Const`: build-dependency features the `ReactorBackend` umbrella forwards as
//!   `<Dependency>/<Feature>` entries in the Mountain `[features]` table.
//!
//! ## Limits
//!
//! - Pure forward data; `Profile_Descriptor::Invariants` checks the authored manifest.

/// Build-dependency features the `ReactorBackend` umbrella forwards as
/// `<Dependency>/<Feature>` entries in the Mountain `[features]` table.
/// Profiles select only `ReactorBackend`; each forward compiles the owning
/// build-script leaf's feature in -reactor builds and never in base builds.
pub const Const: &[(&str, &str)] =
	&[("MountainComposition", "Reactor")];
