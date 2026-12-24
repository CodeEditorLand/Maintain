//! # Test::Build::Verify::Manifest: Manifest cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `WritesManifestFromRouteProductHostAndDiscard`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Manifest/WritesManifestFromRouteProductHostAndDiscard.rs"]
pub mod WritesManifestFromRouteProductHostAndDiscard;
