//! # Test::GenerationRegistry::Ledger: Ledger cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `DiscoveredGeneratorsAreRegisteredOnce`,
//!   `LedgerDeclaresOwnersAndGenerators`, `OutputPathsHaveOneProducer`,
//!   `ProvenanceHeadersMatchProducer`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Ledger/DiscoveredGeneratorsAreRegisteredOnce.rs"]
pub mod DiscoveredGeneratorsAreRegisteredOnce;

#[path = "Ledger/LedgerDeclaresOwnersAndGenerators.rs"]
pub mod LedgerDeclaresOwnersAndGenerators;

#[path = "Ledger/OutputPathsHaveOneProducer.rs"]
pub mod OutputPathsHaveOneProducer;

#[path = "Ledger/ProvenanceHeadersMatchProducer.rs"]
pub mod ProvenanceHeadersMatchProducer;
