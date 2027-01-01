//! # Build::Transaction::Bundle::Handoff::Source_Digest: Digest the compiled Rest inputs: `out`, extensions, product and manifest.

/// Digest the compiled Rest inputs: `out`, extensions, product and manifest.
pub(crate) fn Fn(LandRoot: &Path) -> ErrorResultType<String> {
	let Rest = LandRoot.join("Element/Rest/Target/Microsoft/VSCode");

	let Out = Rest.join("out");

	if !Out.is_dir() {
		return Err(RuntimeErrorEnum::Refused(format!(
			"Rest compiled tree absent at {}: run Rest server before \
			 WorkbenchBundle",
			Out.display()
		)));
	}

	let mut Parts: Vec<String> =
		vec![Store::Runtime::Publish::Digest::Fn(&Out).map_err(|Cause| {
			RuntimeErrorEnum::Refused(format!("Rest out digest: {Cause}"))
		})?];

	for Name in
		["product.json", "extensions.manifest.json", "node_modules.asar"]
	{
		let At = Rest.join(Name);

		if At.is_file() {
			Parts.push(Store::Runtime::Publish::Digest::Fn(&At).map_err(
				|Cause| {
					RuntimeErrorEnum::Refused(format!(
						"Rest {Name} digest: {Cause}"
					))
				},
			)?);
		}
	}

	let Extensions = Rest.join("extensions");

	if Extensions.is_dir() {
		Parts.push(Store::Runtime::Publish::Digest::Fn(&Extensions).map_err(
			|Cause| {
				RuntimeErrorEnum::Refused(format!(
					"Rest extensions digest: {Cause}"
				))
			},
		)?);
	}

	Ok(Kernel::Identity::DigestOf::Fn(&Parts.join("|")))
}

use std::path::Path;

use ::Generator::Runtime::Error::{Result::ErrorResultType, RuntimeErrorEnum};

use crate::Build::Transaction::Bundle::Contract::Handoff::ContractHandoff as Handoff;
use self::Fn as Source_Digest;
