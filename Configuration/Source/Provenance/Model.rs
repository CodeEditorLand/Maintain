//! # Provenance::Model: the `Land.Provenance/1` manifest shape
//!
//! ## Contract
//!
//! - `Manifest`: schema tag, digest algorithm, producer, ledger path and the
//!   `Generators` and `Artifacts` entry lists.
//! - `Entry`: one generator or artifact family with its provenance columns and
//!   recorded input/output digests.
//! - `Digest_Row`: one recorded file, directory, glob, section, symbolic or
//!   missing input/output.
//!
//! ## Limits
//!
//! - Serialization shapes only; `Manifest::Build` computes the values and
//!   `Check` verifies them.

pub mod Manifest;

pub mod Entry;

pub mod Digest_Row;
