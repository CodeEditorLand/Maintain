//! # Derive::Implementation::Read::JSONArray: Read one generated TypeScript array whose marker precedes `= [ ... ]`.
//!
//! ## Contract
//!
//! - `Fn`: Read one generated TypeScript array whose marker precedes `= [ ...
//!   ]`.
//!
//! ## Limits
//!
//! - One leaf of `Derive::Implementation::Read`; the parent module owns the
//!   shared contract.

/// Read one generated TypeScript array whose marker precedes `= [ ... ]`.
pub(crate) fn Fn<T:serde::de::DeserializeOwned>(
	Text:&str,

	Marker:&str,
) -> Result<Vec<T>, String> {

	let Start = Text
		.find(Marker)
		.ok_or_else(|| format!("implementation: missing `{Marker}`"))?;

	let Eq = Text[Start..]
		.find('=')
		.map(|Each| Start + Each)
		.ok_or_else(|| format!("implementation: no `=` after `{Marker}`"))?;

	let Open = Text[Eq..]
		.find('[')
		.map(|Each| Eq + Each)
		.ok_or_else(|| format!("implementation: no array after `{Marker}`"))?;

	let Close = Text.rfind(']').ok_or_else(|| {
		format!("implementation: no array end after `{Marker}`")
	})?;

	if Close <= Open {
		return Err(format!(
			"implementation: malformed array after `{Marker}`"
		));
	}

	serde_json::from_str(&Text[Open..=Close])
		.map_err(|Why| format!("implementation: {Marker}: {Why}"))
}
