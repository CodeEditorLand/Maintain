//! # Query::Exchange: the three construction requests, published immutably
//!
//! ## Contract
//!
//! - `Request::Execute::Fn(Editor, Pin, Store, Request) -> Type<Reply>`: answers
//!   one `Query`, `Export` or `Consume` construction request and publishes its
//!   content-addressed record(s).
//! - `Request::Run::Fn(Editor, Pin, Store) -> Type<()>`: reads one JSON request
//!   from stdin (bounded by `Intake::Contract::Limit::Const`) and writes one
//!   JSON reply to
//!   stdout.
//! - `MUST` publish each record under the SHA-256 of its own JSON (mechanism:
//!   `Record::Seal::Fn` and `Record::Commit::Fn`).
//! - `MUST NOT` let an Element consume its own observation (mechanism:
//!   `Observation.Context.Element != Context.Element` in `Execute`).
//! - Refuses a non-absolute `Store`, a database whose metadata does not name
//!   this derivation and projection, and a record whose bytes no longer hash to
//!   its stored identity (mechanism: `match` and `Result` in `Execute` and
//!   `Record::ReadRecord::Fn`).
//! - Refuses an export naming a missing offer, a generator that is not a
//!   digest, an artifact above `Intake::Contract::ArtifactLimit::Const`, an
//!   artifact that does
//!   not parse as Rust or exposes no public surface, a consumption whose
//!   producer, demand, stage, profile or features disagree with the receipt,
//!   and an observation whose surface no longer re-derives (mechanism: `Result`
//!   and `match`).
//!
//! ## Limits
//!
//! - Does not establish compilation or qualification; the stage is
//!   `Materialized` only.
//! - Does not compare `Host` or `Target` for a `Materialized` observation; only
//!   profile and enabled features must agree
//!   (`Artifact::Compatible::Fn`).
//! - Does not make multi-scope publication one transaction; an orphan record
//!   after a failure is harmless and needs eventual collection.
//!
//! Because: a build script runs before the compiler, so it cannot establish
//! compilation or qualification.
//!
//! Cohesive mechanism: `Request::Execute::Fn`, `Request::Run::Fn`,
//! `Record::ReadRecord::Fn`, `Record::Commit::Fn`, `Record::Reconcile::Fn`,
//! `Artifact::Surface::Fn` and `Artifact::Compatible::Fn` form one
//! construction exchange; the request surface and its immutable records share
//! one contract.
//!
//! Implementation detail: publication stages a database in a temporary
//! directory and publishes with a same-filesystem no-clobber hard link, so a
//! concurrent writer cannot replace an existing record. The stage is
//! `Materialized` only - a build script runs before the compiler, so it cannot
//! establish compilation or qualification, and it does not pretend to.
//!
//! Schema index: `Exchange` declares its artifact, contract, record and
//! request children.

pub mod Artifact;

pub mod Contract;

pub mod Record;

pub mod Request;
