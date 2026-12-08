//! # Identity::Configuration::Digest: the configuration digest
//!
//! ## What this is
//!
//! The seal over one configuration value, under the domain
//! `Land.Identity.Configuration.v1`.
//!
//! ## Why it exists
//!
//! The configuration digest is the answer to "compiled how", and it is what
//! lets two builds of one revision be compared without reading either one's
//! flags. Sealing the value rather than a formatted string keeps the digest a
//! function of the fields a second language can also read.
//!
//! ## What it refuses
//!
//! - The build key's domain: a configuration digest is never the answer to the
//!   whole-build question.
//! - A rendered summary: the digest is taken over the value, so a summary can
//!   change without a key moving and a field cannot.
//!
//! Implementation detail: `Domain` is used by `Fn` alone.

/// The domain string every configuration digest is separated by.
const Domain:&str = "Land.Identity.Configuration.v1";

/// The configuration digest of one value, as 64 hexadecimal characters.
pub fn Fn(Configuration:&super::Struct) -> String {
	super::super::Seal::Fn(Domain, Configuration)
}
