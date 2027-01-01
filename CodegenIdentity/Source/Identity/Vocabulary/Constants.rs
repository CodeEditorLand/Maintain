//! # CodegenIdentity::Identity::Vocabulary::Constants: the vocabulary artifact paths
//!
//! ## Contract
//!
//! - `Producer`: the provenance producer stamp shared with `Maintain Codegen
//!   Identity`.
//! - `Provenance`: the derived-row provenance stamp written into
//!   `Target/Knowledge.redb`.
//! - `Rust`: the folded compile-time Rust module under Common's generated tree.
//! - `ContextKey_Rust`: the shared Rust context-key catalog under Common's
//!   generated tree.
//! - `ContextKey_TypeScript`: the shared TypeScript context-key catalog under
//!   Common's generated TypeScript tree.
//!
//! ## Limits
//!
//! - Paths are relative to the Land root; `Emit` writes the Rust module only
//!   when its bytes differ, writes the two context-key catalogs only when their
//!   bytes differ, and publishes the derived rows into the shared store.

/// The provenance producer stamp.
pub const Producer: &str = "Maintain Codegen Identity";

/// The derived-row provenance stamp.
pub const Provenance: &str =
	"Maintain.Codegen.Identity@identifier-vocabulary/1";

/// The generated Rust vocabulary module.
pub const Rust: &str =
	"Element/Common/Configuration/Source/Generated/IdentifierVocabulary.rs";

/// The generated shared Rust context-key catalog module.
pub const ContextKey_Rust: &str =
	"Element/Common/Configuration/Source/Generated/ContextKey.rs";

/// The generated shared TypeScript context-key catalog module.
pub const ContextKey_TypeScript: &str =
	"Element/Common/TypeScript/Generated/ContextKey.ts";
