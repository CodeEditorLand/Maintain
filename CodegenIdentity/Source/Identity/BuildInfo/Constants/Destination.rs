//! # CodegenIdentity::Identity::BuildInfo::Constants::Destination: the build info projection paths
//!
//! ## Contract
//!
//! - `Rust`: the generated Rust projection consumed through
//!   `Common::Generated::BuildInfo`.
//! - `TypeScript`: the generated TypeScript projection consumed through
//!   `@codeeditorland/common/Generated/BuildInfo.js`.
//! - `Docs`: the generated Markdown projection.
//! - `Tauri`: the tracked Tauri configuration whose `version` field is spliced
//!   to the build info version.

/// The generated Rust projection consumed through
/// `Common::Generated::BuildInfo`.
pub const Rust: &str =
	"Element/Common/Configuration/Source/Generated/BuildInfo.rs";

/// The generated TypeScript projection.
pub const TypeScript: &str = "Element/Common/TypeScript/Generated/BuildInfo.ts";

/// The generated Markdown projection.
pub const Docs: &str = "Documentation/Generated/BuildInfo.md";

/// The tracked Tauri configuration whose `version` field is spliced by
/// `BuildInfo::Emit` (the only writer; build scripts never rewrite it).
pub const Tauri: &str = "Element/Mountain/tauri.conf.json";
