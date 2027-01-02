//! # Derivation::Catalog::Run::Tools::PlatformFreeze: run one domain and return its certificate
//!
//! ## Contract
//!
//! - `Fn(Machine: &Machine, Root: &Path) -> Result<Certificate, Error>`: derives the domain for `Root` and returns the certificate; behavior is preserved verbatim from the former `Run_` helper.
//!
//! ## Limits
//!
//! - One run helper leaf; `Catalog::Run` groups helpers by domain family.

pub(crate) fn Fn(
	Machine: &Machine,

	Root: &Path,
) -> Result<Certificate, Error> {
	let Outcome = Machine
		.Derive::<Store::Build::Freeze::Platform::Derivation::PlatformFreeze>(
		&Store::Build::Freeze::Platform::Derivation::Input {
			Root: Root.to_path_buf(),
			Variant: "default".to_string(),
			Env: BBTreeMap::new(),
		},
	)?;

	Ok(Outcome.Certificate)
}

use std::path::Path;

use Hosted::Derivation::{Certificate, Error, Machine};

use bbtree::unsync::BBTreeMap;
