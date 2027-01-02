//! # CodegenIdentity::Identity::Vocabulary::Constants: the vocabulary artifact paths
//!
//! ## Contract
//!
//! - `Producer`: the provenance producer stamp shared with `Maintain Codegen
//!   Identity`.
//! - `Provenance`: the derived-row provenance stamp written into
//!   `Target/Knowledge.redb`.
//! - `Rust`: the folded compile-time Rust module under Common's generated tree.
//! - `ContextKey_Rust`: the compact Rust context-key typed accessor under
//!   Common's generated tree.
//! - `ContextKey_TypeScript`: the shared TypeScript context-key catalog under
//!   Common's generated TypeScript tree.
//! - `SemanticTokenTypes_TypeScript` / `SemanticTokenModifiers_TypeScript`: the
//!   recorded Sky TypeScript canonical semantic-token legend modules emitted
//!   from the Common legend table.
//!
//! ## Limits
//!
//! - Paths are relative to the Land root; `Emit` writes the Rust module only
//!   when its bytes differ, writes the Rust context-key accessor and the
//!   TypeScript catalog only when their bytes differ, and publishes the derived
//!   rows into the shared store.

/// The provenance producer stamp.
pub const Producer: &str = "Maintain Codegen Identity";

/// The derived-row provenance stamp.
pub const Provenance: &str =
	"Maintain.Codegen.Identity@identifier-vocabulary/1";

/// The generated Rust vocabulary module.
pub const Rust: &str =
	"Element/Common/Configuration/Source/Generated/IdentifierVocabulary.rs";

/// The generated Rust context-key typed accessor module.
pub const ContextKey_Rust: &str =
	"Element/Common/Configuration/Source/Generated/ContextKey.rs";

/// The generated shared TypeScript context-key catalog module.
pub const ContextKey_TypeScript: &str =
	"Element/Common/TypeScript/Generated/ContextKey.ts";

/// The recorded Sky TypeScript canonical semantic-token types module.
pub const SemanticTokenTypes_TypeScript: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Value/CanonicalTokenTypes.ts";

/// The recorded Sky TypeScript canonical semantic-token modifiers module.
pub const SemanticTokenModifiers_TypeScript: &str =
	"Element/Sky/Source/Function/Sky/Bridge/InstallLanguageFeatures/Value/CanonicalTokenModifiers.ts";
