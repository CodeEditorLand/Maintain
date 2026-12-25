//! # Test::DispatchRoutes::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extracted`, `Collector`, `VocabularyConstant`,
//!   `WalkTokens`, `LiteralTokens`, `Vocabulary`, `ChannelWires`,
//!   `RegistryWires`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Support/Extracted.rs"]
pub mod Extracted;

#[path = "Support/Collector.rs"]
pub mod Collector;

#[path = "Support/VocabularyConstant.rs"]
pub mod VocabularyConstant;

#[path = "Support/WalkTokens.rs"]
pub mod WalkTokens;

#[path = "Support/LiteralTokens.rs"]
pub mod LiteralTokens;

#[path = "Support/Vocabulary.rs"]
pub mod Vocabulary;

#[path = "Support/ChannelWires.rs"]
pub mod ChannelWires;

#[path = "Support/RegistryWires.rs"]
pub mod RegistryWires;
