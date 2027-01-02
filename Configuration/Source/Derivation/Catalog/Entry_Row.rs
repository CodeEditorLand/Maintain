//! # Derivation::Catalog::Entry_Row: one registered derivation domain row
//!
//! ## Contract
//!
//! - `Struct` is the public entry row `Catalog::Entry` (alias in the `Catalog` router): identity, version, description, generation-ledger projection and typed `Run`/`Emit`/`Check` behavior pointers.
//!
//! ## Limits
//!
//! - Data row only; `Catalog::All::Fn` pairs registry rows with behavior adapters.

/// One registered derivation domain.
#[derive(Clone, Copy)]
pub struct Struct {
	pub ID: &'static str,

	pub Version: &'static str,

	pub Description: &'static str,

	/// Generation-ledger projection of this domain (from
	/// `Registry::Derivations()`).
	pub Ledger: Ledger_Row,

	pub Run: fn(&Machine, &Path) -> Result<Certificate, Error>,

	/// Derive and write the domain's artifacts write-if-changed.
	pub Emit: fn(&Machine, &Path) -> Result<Vec<Emitted>, Error>,

	/// Derive and report every stale or missing artifact path; writes nothing.
	pub Check: fn(&Machine, &Path) -> Result<Vec<String>, Error>,
}

use std::path::Path;

use Hosted::Derivation::{Certificate, Emitted, Error, Machine};

use ::GeneratorRegistry::Ledger::Ledger_Row::Struct as Ledger_Row;
