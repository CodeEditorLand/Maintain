//! # Test::DispatchRoutes::Support: Support cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `Extracted`, `Collector`, `VocabularyConstant`, `WalkTokens`, `LiteralTokens`, `Vocabulary`, `ChannelWires`, `RegistryWires`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Extracted;

pub mod Collector;

pub mod VocabularyConstant;

pub mod WalkTokens;

pub mod LiteralTokens;

pub mod Vocabulary;

pub mod ChannelWires;

pub mod RegistryWires;
