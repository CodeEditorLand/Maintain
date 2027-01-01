//! # Build::Driver::CLI::Producer::Require_Closed: require the Rest/Tree junction to be closed and return its digest

/// Require the existing store's `Rest/Tree` junction to be closed and return
/// its digest (empty when the junction records none).
///
/// `After` names the step in the refusal, e.g. `compile`, `stage` or `build`.
///
/// # Errors
///
/// Returns the store error, or a refusal naming `After` and the junction
/// sentence when the junction is not closed.
pub(crate) fn Fn(
	Knowledge: &std::path::Path,

	Variant: &str,

	After: &str,
) -> Result<String, String> {
	let Need = super::Tree_Need::Fn(Variant);

	let One = Store::Runtime::Junction::Fn(Knowledge, &Need)
		.map_err(|Cause| format!("{Cause}"))?;

	if One.State != Store::Runtime::Junction::State::JunctionStateEnum::Closed {
		return Err(format!(
			"Rest/Tree not closed after {After}: {}",
			One.Sentence()
		));
	}

	Ok(One.Digest.unwrap_or_default())
}
