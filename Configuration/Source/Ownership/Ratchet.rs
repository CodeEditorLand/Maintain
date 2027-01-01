//! # Ownership::Ratchet: shrink-only baseline of accepted legacy ownership findings
//!
//! ## Contract
//!
//! - `Entry`: the stable identity of one accepted finding (`Kind`, `Path`,
//!   `Producer`, `Consumer`); the free-text `Detail` is not part of the key.
//! - `Accepted`: the remaining legacy findings after the 2026-12-28 burndown:
//!   none. The ownership gate and `Build::Order` block every finding; an empty
//!   table keeps the shrink-only ratchet shape and the typed identity lookup.
//! - `Accepts` / `Accepts_Finding`: typed membership lookup used by
//!   `Ownership::Check` and `Build::Order`.
//! - `MUST` shrink: remove entries as their migration lands (redb rows or typed
//!   projections for JSON, producer rows for unowned mirrors, declared
//!   consumers for reads). Never add an entry to silence a new violation.
//!
//! ## Limits
//!
//! - This is a typed Rust ratchet, not a generated artifact and not a JSON
//!   baseline; it contains only finding identities, never artifact contents.

/// One accepted legacy ownership finding identity.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Entry {
	/// Ownership finding kind (`ArtifactWithoutProducer`,
	/// `InternalJSONArtifact`, ...).
	pub Kind: &'static str,

	/// Artifact or referenced generated path.
	pub Path: &'static str,

	/// Producer id involved, when known.
	pub Producer: &'static str,

	/// Consumer Element/crate involved, when known.
	pub Consumer: &'static str,
}

/// Accepted legacy findings, sorted by kind, path, producer and consumer.
pub static Accepted: &[Entry] = &[];

/// Whether the given finding identity is accepted by the legacy ratchet.
pub fn Accepts(Kind: &str, Path: &str, Producer: &str, Consumer: &str) -> bool {
	Accepted.iter().any(|Each| {
		Each.Kind == Kind
			&& Each.Path == Path
			&& Each.Producer == Producer
			&& Each.Consumer == Consumer
	})
}

/// Whether one derived ownership finding is accepted by the legacy ratchet.
pub fn Accepts_Finding(Finding: &super::Model::Finding) -> bool {
	Accepts(&Finding.Kind, &Finding.Path, &Finding.Producer, &Finding.Consumer)
}
