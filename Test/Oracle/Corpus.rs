//! # Test::Oracle::Corpus: Corpus cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles`, `WorkingPathsAreSortedSoACorpusIsDeterministic`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles;

pub mod WorkingPathsAreSortedSoACorpusIsDeterministic;
