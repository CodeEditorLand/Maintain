//! # Provenance::Check::Context: semantic context digest of the ledger and certificate state
//!
//! ## Contract
//!
//! - `Context_Digest(Root, Ledger, Snapshot) -> String`: semantic context
//!   digest of the ledger and certificate state one provenance check verifies:
//!   every non-retired generator row and artifact row field, each generator
//!   source's existence, every declared certificate's content digest plus
//!   current input/output Merkle section roots and the per-shard Merkle root.
//! - `Context_Digest_With(Root, Ledger, Snapshot, Shard_Roots) -> String`: the
//!   same digest over caller-supplied per-shard Merkle roots, so a caller that
//!   already verified the shards does not read the store member tables a second
//!   time.
//! - `Certificate_Context` and `Source_Exists`: the per-certificate content and
//!   section-root projection and the source-existence flag helpers.
//!
//! ## Limits
//!
//! - Read-only digest computation; the parent module owns the shared contract.

pub mod Certificate_Context;

pub mod Context_Digest;

pub mod Context_Digest_With;

pub mod Source_Exists;
