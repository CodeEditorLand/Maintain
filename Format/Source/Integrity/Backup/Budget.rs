//! # Format::Integrity::Backup::Budget: total bytes the pre-external snapshot may hold

/// Maximum total bytes snapshotted before external formatters run.
pub const Const: usize = 64 * 1024 * 1024;
