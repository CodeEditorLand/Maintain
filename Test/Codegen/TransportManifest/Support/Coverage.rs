//! # Test::Codegen::TransportManifest::Support::Coverage: set coverage with missing/extra diagnostics

/// Compare expected and actual row identity sets; Err names missing and extra rows.
pub(crate) fn Fn(
	Expected:&bbtree::unsync::BBTreeSet<String>,

	Actual:&bbtree::unsync::BBTreeSet<String>,

	Label:&str,
) -> Result<(), String> {

	if Expected.is_empty() {
		return Err(format!(
			"coverage `{Label}`: expected row set is empty"
		));
	}

	let Missing:Vec<&String> = Expected.difference(Actual).collect();

	let Extra:Vec<&String> = Actual.difference(Expected).collect();

	if Missing.is_empty() && Extra.is_empty() {
		return Ok(());
	}

	Err(format!(
		"coverage `{Label}`: missing {Missing:?}; extra {Extra:?}"
	))
}
