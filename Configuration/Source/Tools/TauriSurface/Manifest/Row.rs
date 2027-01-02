//! # Tools::TauriSurface::Manifest::Row: the surface manifest and manifest artefact rows
//!
//! ## Contract
//!
//! - Schema index: declares the children `ManifestArtifact`, `SurfaceManifest`;
//!   holds no definition of its own.
//! - Each child owns its own contract; the nameless leaf items (`Fn`, `Struct`,
//!   `Enum`, `Const`, `Type`) are reached by their full path.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Because: the surface manifest and manifest artefact rows.

pub mod ManifestArtifact;

pub mod SurfaceManifest;
