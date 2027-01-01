//! # CLI::Run::Generate::Provenance: write or verify the generated-artifact provenance manifest
//!
//! ## Contract
//!
//! - `Fn(<Root>, <Check>, <JSON>) -> Type<()>`: the `Provenance` verb:
//!   - default: derive the manifest through `Hosted::Derivation::Machine` and
//!     publish the typed `Derived::ProvenanceLedger` rows to
//!     `Target/Knowledge.redb` only when they differ;
//!   - `--Check`: verify metadata, certificate links, headers and every
//!     recorded input/output SHA-256 without writing; exit status 1 when any
//!     finding remains;
//!   - `--JSON`: print `{ ok, groups, changed, findings }` instead of text.
//! - Every finding prints its exact regeneration command.
//!
//! ## Limits
//!
//! - Writes only the provenance manifest; each generator owns its artifacts.

/// Write or verify the generated-artifact provenance manifest.
pub fn Fn(
	Root: Option<std::path::PathBuf>,

	Check: bool,

	JSON: bool,
) -> ErrorResultType<()> {
	let Root = match Root {
		Some(Each) => {
			if Each.is_absolute() {
				Each
			} else {
				std::env::current_dir()?.join(Each)
			}
		},

		None => ::Runtime::Root::Fn::Fn()?,
	};

	let Outcome = crate::Provenance::Run::Fn(&Root, Check)
		.map_err(::Generator::Runtime::Error::RuntimeErrorEnum::Refused)?;

	let Groups = crate::Provenance::Run::Group_Count(&Outcome);

	if JSON {
		let Value = crate::Provenance::Report::JSON(
			&Outcome.Findings,
			Groups,
			Outcome.Changed,
		);

		let Text = serde_json::to_string_pretty(&Value).map_err(|Why| {
			::Generator::Runtime::Error::RuntimeErrorEnum::Refused(
				Why.to_string(),
			)
		})?;

		println!("{Text}");
	} else {
		print!(
			"{}",
			crate::Provenance::Report::Text(
				&Outcome.Findings,
				Groups,
				Outcome.Changed,
				Check,
			)
		);
	}

	if Check && !Outcome.Findings.is_empty() {
		std::process::exit(1);
	}

	Ok(())
}

use ::Generator::Runtime::Error::Result::ErrorResultType;
use ::Runtime::Root;
