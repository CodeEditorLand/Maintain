//! # Manual::Text::Resolve: substitute variables into an authored page source

use std::collections::BTreeMap;

/// Substitute every `{{Name}}` variable into an authored page source.
///
/// # Errors
///
/// Returns an error when the source has an unclosed variable or names a
/// variable the page does not provide.
pub fn Fn(
	Source:&str,

	Values:&BTreeMap<String, String>,

	Name:&str,
) -> Result<String, String> {

	let mut Out = String::with_capacity(Source.len());

	let mut Rest = Source;

	while let Some(Start) = Rest.find("{{") {
		Out.push_str(&Rest[..Start]);

		let After = &Rest[Start + 2..];

		let Some(End) = After.find("}}") else {
			return Err(format!("{Name}: unclosed template variable"));
		};

		let Key = After[..End].trim();

		let Some(Value) = Values.get(Key) else {
			return Err(format!(
				"{Name}: unknown template variable {{{{{Key}}}}}"
			));
		};

		Out.push_str(Value);

		Rest = &After[End + 2..];
	}

	Out.push_str(Rest);

	Ok(Out)
}
