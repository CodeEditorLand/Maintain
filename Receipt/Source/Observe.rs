//! # Receipt::Observe: observe a services fact into a receipt
//!
//! ## Contract
//!
//! - `Fn(Path, Subject, Variant, Tree, Facts) -> Result<Type::ReceiptReceipt,
//!   Fault::ReceiptFaultEnum>`: records each service ID from `Facts` with the
//!   digest of its module, or `"absent"`, sorted by `ID`, with verdict
//!   `"observed"`.
//! - Refuses facts that cannot be loaded as `Fault::ReceiptFaultEnum::Tree` and
//!   a receipt that cannot be serialised or written as
//!   `Fault::ReceiptFaultEnum::Write`.
//!
//! ## Limits
//!
//! - A service whose module is absent is recorded as `absent`, not skipped.

/// Observe a services fact: which services the tree actually implements, and
/// the digest of each one's module.
///
/// This is the receipt the substitution ladder compares against, because its
/// ids are service ids. A tree receipt's ids are file paths, and a plan over
/// services reconciled against it reports every row as missing - true, and
/// useless.
///
/// # Errors
///
/// Returns `Fault::ReceiptFaultEnum::Tree` when `Facts` cannot be loaded, and
/// `Fault::ReceiptFaultEnum::Write` when the receipt cannot be serialised or
/// written.
pub fn Fn(
	Path: &Path,

	Subject: &str,

	Variant: &str,

	Tree: &Path,

	Facts: &Path,
) -> Result<Type::ReceiptReceipt, Fault::ReceiptFaultEnum> {
	let Facts = ::Resolve::Load::Fn(Facts)
		.map_err(|Each| Fault::ReceiptFaultEnum::Tree(format!("{Each}")))?;

	let mut Observed = {
		let Eliminated: Vec<Observed::ReceiptObserved> = Facts
			.Services
			.par_iter()
			.map(|Each| {
				let At = Tree.join(&Each.Module);

				Observed::ReceiptObserved {
					Digest: match Hosted::Digest::Stream::Read(&At) {
						Ok((Digest, _)) => Digest,

						// A service whose module is absent is recorded as
						// absent, not skipped: a row that vanishes is
						// indistinguishable from a row that passed.
						Err(_) => String::from("absent"),
					},
					ID: Each.ID.clone(),
				}
			})
			.collect();

		Eliminated
	};

	Observed.sort_by(|A, B| A.ID.cmp(&B.ID));

	let Receipt = Type::ReceiptReceipt {
		Observed,

		Schema: Schema::Const.to_string(),

		Subject: Subject.to_string(),

		Variant: Variant.to_string(),

		Verdict: String::from("observed"),
	};

	super::Persist::Fn(Path, &Receipt)
}

use std::path::Path;

use rayon::prelude::*;
use Identity::Digest;

use super::{Fault, Observed, Schema, Type};
