//! # Derive::Implementation::Parse: the implementation ledger text parsers
//!
//! ## Contract
//!
//! - `Schema index`: declares `ArmLiterals`, `CountLines`, `DeclaredLen`,
//!   `Prefixes`, `UsizeConst`, `Vocabulary`, `VocabularyRefs`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Parse/ArmLiterals.rs"]
pub mod ArmLiterals;

#[path = "Parse/CountLines.rs"]
pub mod CountLines;

#[path = "Parse/DeclaredLen.rs"]
pub mod DeclaredLen;

#[path = "Parse/Prefixes.rs"]
pub mod Prefixes;

#[path = "Parse/UsizeConst.rs"]
pub mod UsizeConst;

#[path = "Parse/Vocabulary.rs"]
pub mod Vocabulary;

#[path = "Parse/VocabularyRefs.rs"]
pub mod VocabularyRefs;
