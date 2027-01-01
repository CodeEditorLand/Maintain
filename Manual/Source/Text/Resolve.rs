//! # Manual::Text::Resolve: substitute variables into an authored page source

use bbtree::unsync::BBTreeMap;

/// Substitute every `{{Name}}` variable into an authored page source.
///
/// # Errors
///
/// Returns an error when the source has an unclosed variable or names a
/// variable the page does not provide.
pub fn Fn(
	Source: &str,

	Values: &BBTreeMap<String, String>,

	Name: &str,
) -> Result<String, String> {
	let mut Out = Hosted::Text::Builder::TextBuilderRow::New();

	let mut Rest = Source;

	while let Some(Start) = Rest.find("{{") {
		Out.Text(&Rest[..Start]);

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

		Out.Text(Value);

		Rest = &After[End + 2..];
	}

	Out.Text(Rest);

	Ok(Out.Finish())
}
