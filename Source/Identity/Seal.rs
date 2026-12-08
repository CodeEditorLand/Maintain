//! # Identity::Seal: one domain, one separator, one digest
//!
//! ## What this is
//!
//! SHA-256 over a domain string, one newline and the canonical bytes of a
//! value, written as 64 lowercase hexadecimal characters.
//!
//! ## Why it exists
//!
//! Every digest in this context is the same act over different data - a source
//! snapshot, a dependency resolution, a configuration, the whole record - and
//! doing it once means the separator, the encoding and the hex case cannot
//! differ between them. Domain separation is what keeps a revision digest from
//! ever standing in for a build key taken over the same bytes: they answer
//! different questions about different data.
//!
//! ## What it refuses
//!
//! - A short digest: twelve characters are a projection for a console, and a
//!   shortened key is never returned here.
//! - A digest of a digest: the seal is taken over the canonical value and
//!   nothing else, so it can never include itself or the artifact it names.
//! - An empty domain: a caller states which question it is asking, because a
//!   digest with no domain is a digest whose purpose nobody recorded.
//! - A second separator: the newline is stated here, published in the vectors,
//!   and is the only byte between the domain and the value.
//!
//! Implementation detail: the hex fold is used by `Fn` alone.

use serde::Serialize;
use sha2::{Digest, Sha256};

/// The one byte between the domain string and the canonical value.
const Separator:u8 = 0x0A;

/// The domain-separated digest of one value, as 64 hexadecimal characters.
pub fn Fn<Value:Serialize>(Domain:&str, Value:&Value) -> String {
	let Canonical = super::Canonical::Fn(Value);

	let mut Hasher = Sha256::new();

	Hasher.update(Domain.as_bytes());

	Hasher.update([Separator]);

	Hasher.update(Canonical.as_bytes());

	super::Hex::Fn(Hasher.finalize().as_slice())
}
