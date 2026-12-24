//! # Test::GenerationRegistry::Ledger: Ledger cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `DiscoveredGeneratorsAreRegisteredOnce`, `LedgerDeclaresOwnersAndGenerators`, `OutputPathsHaveOneProducer`, `ProvenanceHeadersMatchProducer`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod DiscoveredGeneratorsAreRegisteredOnce;

pub mod LedgerDeclaresOwnersAndGenerators;

pub mod OutputPathsHaveOneProducer;

pub mod ProvenanceHeadersMatchProducer;
