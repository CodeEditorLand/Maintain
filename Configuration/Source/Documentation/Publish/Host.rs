//! # Documentation::Publish::Host: the published base URL of one rustdoc tree
//!
//! ## Contract
//!
//! - `Aggregate_URL`: the aggregate index host (`https://rust.documentation.editor.land/`).
//! - `Fn(Name) -> String`: the base URL for one tree: the aggregate host for
//!   `aggregate`, otherwise `https://rust.documentation.<lowercase-name>.editor.land/`
//!   (for example `rust.documentation.water.editor.land`,
//!   `rust.documentation.mountain.editor.land`,
//!   `rust.documentation.common.editor.land`).
//! - `Validate(Name, URL) -> Result<(), String>`: proves `Name` is a simple
//!   publish tree name (alphanumeric, `-`, `_`; starts and ends alphanumeric)
//!   and `URL` is exactly that host mapping on `editor.land` over HTTPS.
//!
//! ## Limits
//!
//! - One host per tree; no path mapping, redirects or Cloudflare project ids.

/// The aggregate index host.
pub const Aggregate_URL: &str = "https://rust.documentation.editor.land/";

/// The published base URL for one tree.
pub fn Fn(Name: &str) -> String {
	match Name == crate::Documentation::Render::Aggregate::Const {
		true => Aggregate_URL.to_string(),

		false => {
			format!(
				"https://rust.documentation.{}.editor.land/",
				Name.to_ascii_lowercase()
			)
		},
	}
}

/// Validate that `URL` is exactly the published base URL of `Name` on the
/// editor.land host.
pub fn Validate(Name: &str, URL: &str) -> Result<(), String> {
	let Valid_Edges = Name
		.as_bytes()
		.first()
		.is_some_and(|Each| Each.is_ascii_alphanumeric())
		&& Name
			.as_bytes()
			.last()
			.is_some_and(|Each| Each.is_ascii_alphanumeric());

	if Name.is_empty()
		|| Name.chars().any(|Each| {
			!(Each.is_ascii_alphanumeric() || Each == '-' || Each == '_')
		})
		|| !Valid_Edges
	{
		return Err(format!("invalid publish tree name: {Name}"));
	}

	let Expected = Fn(Name);

	if URL != Expected {
		return Err(format!(
			"host mapping mismatch for {Name}: expected {Expected}, found {URL}"
		));
	}

	if !URL.starts_with("https://rust.documentation.")
		|| !URL.ends_with(".editor.land/")
		|| URL.contains(' ')
		|| URL.contains('\t')
		|| URL.contains('\n')
	{
		return Err(format!("invalid publish host: {URL}"));
	}

	Ok(())
}
