//! # Knowledge: the records a construction can be rebuilt from
//!
//! ## What this is
//!
//! The bounded context that stores typed semantic records in three databases -
//! the Map Maintain owns, the Plan one Element consumes, and the Export a
//! build returns - and the identity each record is addressed by.
//!
//! ## Why it exists
//!
//! A construction decision that lives only in a build script cannot be read by
//! the next Element, compared with the upstream it came from, or reconciled
//! with what a build actually produced. Persisting the record, under an
//! identity derived from its canonical bytes, makes the decision a fact a
//! reader can open rather than a behaviour someone has to rediscover.
//!
//! The storage engine is redb: one file, one writer, read-only readers, and no
//! runtime dependency in the shipped application.
//!
//! ## What it refuses
//!
//! - A record without an identity: every write is addressed by the digest of
//!   its canonical bytes, never by a path or a counter.
//! - A second serialisation: values are the same canonical JSON the identity
//!   kernel already seals, so a record and its digest cannot disagree.
//! - A global graph: a Plan carries the records its consumer requires and
//!   nothing else.
//!
//! Schema index: `Knowledge` declares the context's modules.

pub mod Database;

pub mod Export;

pub mod Identity;

pub mod Ask;

pub mod Claim;

pub mod Dispatch;

pub mod Duplicate;

pub mod Ingest;

pub mod Publish;

pub mod Round;

pub mod Placement;

pub mod Pages;

pub mod Workaround;

pub mod ReadOnly;

pub mod Reader;

pub mod Reconcile;

pub mod Record;

pub mod Scope;
