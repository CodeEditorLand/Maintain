//! # Test::Identity::Query::Cases: Cases cases
//!
//! ## Contract
//!
//! - `Schema index`: declares `AFreshDatabaseAgrees`,
//!   `ARepeatedQueryIsMemoised`, `ChangingTheRecordMovesTheKey`,
//!   `TheQueryAgreesWithTheKernel`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Cases/AFreshDatabaseAgrees.rs"]
pub mod AFreshDatabaseAgrees;

#[path = "Cases/ARepeatedQueryIsMemoised.rs"]
pub mod ARepeatedQueryIsMemoised;

#[path = "Cases/ChangingTheRecordMovesTheKey.rs"]
pub mod ChangingTheRecordMovesTheKey;

#[path = "Cases/TheQueryAgreesWithTheKernel.rs"]
pub mod TheQueryAgreesWithTheKernel;
