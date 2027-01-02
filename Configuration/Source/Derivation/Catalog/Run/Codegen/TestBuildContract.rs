//! # Derivation::Catalog::Run::Codegen::TestBuildContract: run one domain and return its certificate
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
	let Outcome = Machine.Derive::<crate::Derivation::TestBuild::Domain::Struct>(
		&crate::Derivation::TestBuild::Input::Struct { Root: Root.to_path_buf() },
	)?;

	Ok(Outcome.Certificate)
}

use std::path::Path;

use Hosted::Derivation::{Certificate, Error, Machine};
