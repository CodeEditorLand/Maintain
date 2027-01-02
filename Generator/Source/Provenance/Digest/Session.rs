//! # Provenance::Digest::Session: one run's memoized provenance digest session view
//!
//! ## Contract
//!
//! - `Struct<'a>` is a thin view over the one
//!   `Hosted::Certificate::Session::Struct<'a, Derived_Resolver::Struct<'a>>`:
//!   `New(Root, Option<&Snapshot>)` builds the Store::Derived resolver and the
//!   Hosted session (which binds the shared `Hosted::Scan` cache and the
//!   opt-in Scan-layout persistent file-digest policy).
//! - Public methods forward to the Hosted owner: `Root`, `Input`/`Output`,
//!   `Certificate_Row`, `Certificate_Row_State`, `Certificate_Section_Root` and
//!   `Fresh_With_Session`; the file/directory/glob/section and certificate-row
//!   memo maps are owned by `Hosted::Certificate::Session` (no second map or
//!   compute path lives here).
//! - `MUST` stay `Sync` for the bounded parallel manifest and check pools and
//!   `MUST` preserve every row, state, section root and finding identity.
//!
//! ## Limits
//!
//! - Advisory process cache only; a changed byte is always observed by the next
//!   session. Domain policy (snapshot, KnowledgeDCE composite globs, sections)
//!   stays with `Derived_Resolver` and `Section`.

pub struct Struct<'a> {
	Inner: Hosted::Certificate::Session::Struct<
		'a,
		Derived_Resolver::Struct<'a>,
	>,
}

pub mod Certificate;

pub mod Declared;

pub mod Digests;

pub mod Fresh_With_Session;

pub mod New;

pub mod Root;

use crate::Provenance::Digest::Certificate::Derived_Resolver;
