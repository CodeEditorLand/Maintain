//! # Derivation::Catalog::Run::Tools::NLS: run one domain and return its certificate
//!
//! ## Contract
//!
//! - `Fn(Machine: &Machine, Root: &Path) -> Result<Certificate, Error>`: derives the domain for `Root` and returns the certificate; behavior is preserved verbatim from the former `Run_` helper.
//!
//! ## Limits
//!
//! - One run helper leaf; `Catalog::Run` groups helpers by domain family.

pub(crate) fn Fn(Machine: &Machine, Root: &Path) -> Result<Certificate, Error> {
	let Outcome = Machine.Derive::<crate::Tools::Derive::NLSDomain>(
		&crate::Tools::Derive::NLSInput {
			Root: Root.to_path_buf(),
			Locale: None,
			Directories: Vec::new(),
		},
	)?;

	Ok(Outcome.Certificate)
}

use std::path::Path;

use Hosted::Derivation::{Certificate, Error, Machine};
