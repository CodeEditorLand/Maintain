//! # Performance::Metrics::Test::Cache: cache row and layout unit tests
//!
//! ## Contract
//!
//! - `Schema index`: declares
//!   `Cache_Layout_Rows_Pin_Owner_Specific_Gc_Exceptions`,
//!   `Cache_Layout_Rows_Project_Usage_Metadata_And_JSONL`,
//!   `Cache_Layout_Rows_Reflect_Shared_Collect_Gc`,
//!   `Cache_Row_Projects_Expiry_Refusals_And_Corruption`,
//!   `Cache_Shard_Rows_Project_Compaction_Gc_And_Migration_Metrics`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

pub mod Cache_Layout_Rows_Pin_Owner_Specific_Gc_Exceptions;

pub mod Cache_Layout_Rows_Project_Usage_Metadata_And_JSONL;

pub mod Cache_Layout_Rows_Reflect_Shared_Collect_Gc;

pub mod Cache_Row_Projects_Expiry_Refusals_And_Corruption;

pub mod Cache_Shard_Rows_Project_Compaction_Gc_And_Migration_Metrics;
