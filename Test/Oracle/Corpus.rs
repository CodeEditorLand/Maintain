//! # Test::Oracle::Corpus: Corpus cases
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles`,
//!   `WorkingPathsAreSortedSoACorpusIsDeterministic`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Corpus/TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles.rs"]
pub mod TreeSkipsFailedModulesAndOnlyCountsNonSourceFiles;

#[path = "Corpus/WorkingPathsAreSortedSoACorpusIsDeterministic.rs"]
pub mod WorkingPathsAreSortedSoACorpusIsDeterministic;
