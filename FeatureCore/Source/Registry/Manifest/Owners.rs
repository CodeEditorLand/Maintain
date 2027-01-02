//! # FeatureCore::Registry::Manifest::Owners: owning crate Cargo manifest paths
//!
//! ## Contract
//!
//! - `Const`: owning crate -> its authored Cargo manifest, relative to the Land root.
//!
//! ## Limits
//!
//! - Pure path data; `Read::Fn` parses the manifests.

/// Owning crate -> its authored Cargo manifest, relative to the Land root.
pub const Const: &[(&str, &str)] = &[
	("Mountain", "Element/Mountain/Cargo.toml"),
	("Rest", "Element/Rest/Cargo.toml"),
	("Maintain", "Element/Maintain/Cargo.toml"),
	("Air", "Element/Air/Cargo.toml"),
];
