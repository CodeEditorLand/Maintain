//! # Provenance::Digest::Configuration: configuration digest and cache-location exclusion policy
//!
//! ## Contract
//!
//! - `Configuration_Digest::Fn` digests the process configuration relevant to stage outputs.
//! - `Cache_Location::Fn` excludes cache-location and cache-tuning variables from that identity.
//!
//! ## Limits
//!
//! - Only a digest is recorded; no environment value is stored or printed.

pub mod Cache_Location;

pub mod Configuration_Digest;
