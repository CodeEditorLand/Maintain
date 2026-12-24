//! # Derive::Implementation::Parse: the implementation ledger text parsers
//!
//! ## Contract
//!
//! - `Schema index`: declares `ArmLiterals`, `CountLines`, `DeclaredLen`, `Prefixes`, `UsizeConst`, `Vocabulary`, `VocabularyRefs`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod ArmLiterals;

pub mod CountLines;

pub mod DeclaredLen;

pub mod Prefixes;

pub mod UsizeConst;

pub mod Vocabulary;

pub mod VocabularyRefs;
