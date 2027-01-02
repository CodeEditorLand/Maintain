//! # Derivation::Catalog::Behavior::Struct: typed behavior adapter for one catalog domain
//!
//! ## Contract
//!
//! - `Struct` holds the domain id/version accessors and the `Run`/`Emit`/`Check` function pointers one catalog behavior row contributes.
//!
//! ## Limits
//!
//! - Private catalog vocabulary; `Behavior::List::Fn` orders every row.

/// Typed behaviour for one catalog domain.
#[derive(Clone, Copy)]
pub(crate) struct Struct {
	pub(crate) ID: &'static str,

	pub(crate) Domain_ID: fn() -> &'static str,

	pub(crate) Version: fn() -> &'static str,

	pub(crate) Run: fn(&Machine, &Path) -> Result<Certificate, Error>,

	pub(crate) Emit: fn(&Machine, &Path) -> Result<Vec<Emitted>, Error>,

	pub(crate) Check: fn(&Machine, &Path) -> Result<Vec<String>, Error>,
}

use std::path::Path;

use Hosted::Derivation::{Certificate, Emitted, Error, Machine};
