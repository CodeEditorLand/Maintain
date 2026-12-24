//! # Test::Identity::Query::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `AFreshDatabaseAgrees`, `ARepeatedQueryIsMemoised`, `ChangingTheRecordMovesTheKey`, `TheQueryAgreesWithTheKernel`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod AFreshDatabaseAgrees;

pub mod ARepeatedQueryIsMemoised;

pub mod ChangingTheRecordMovesTheKey;

pub mod TheQueryAgreesWithTheKernel;
