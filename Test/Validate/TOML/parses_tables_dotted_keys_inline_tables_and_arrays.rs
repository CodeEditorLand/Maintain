//! # Test::Validate::TOML::parses_tables_dotted_keys_inline_tables_and_arrays: Parses tables dotted keys inline tables and arrays.

/// Parses tables dotted keys inline tables and arrays.
#[test]
fn parses_tables_dotted_keys_inline_tables_and_arrays() {
	let Parsed = Parse::TOML::TOML::Fn(
		&[
			"# comment",

			"version = 1",

			"",

			"[pair.alpha]",

			"cargo_profile = \"dev\"",

			"",

			"[alias]",

			"land-alpha = \"--config x build -p Mountain --features A,B\"",

			"",

			"[dependencies]",

			"Alpha = { workspace = true, features = [\"A\", \"B\"], default-features = false }",

			"target.'cfg(windows)'.dependencies = { Beta = { path = \"../Beta\" } }",

			"",

			"[[permission]]",

			"identifier = \"allow-x\"",

			"commands.allow = [",

			"\t\"One\", # trailing comment",

			"\t\"Two\",",

			"]",

			"",

			"[[permission]]",

			"identifier = \"allow-y\"",

			"commands.allow = [\"Three\"]",
		]
		.join("\n"),

		"sample.toml",
	)
	.expect("valid TOML");

	assert_eq!(
		Parsed.get("version").and_then(toml::Value::as_integer),
		Some(1)
	);

	assert_eq!(
		Parse::TOML::Get_Path::Fn(&Parsed, &["pair", "alpha", "cargo_profile"])
			.and_then(toml::Value::as_str),
		Some("dev")
	);

	assert_eq!(
		Parse::TOML::Get_Path::Fn(&Parsed, &["alias", "land-alpha"])
			.and_then(toml::Value::as_str),
		Some("--config x build -p Mountain --features A,B")
	);

	assert_eq!(
		Parse::TOML::Get_Path::Fn(
			&Parsed,
			&["dependencies", "Alpha", "default-features"]
		)
		.and_then(toml::Value::as_bool),
		Some(false)
	);

	assert_eq!(
		Parse::TOML::Get_Path::Fn(
			&Parsed,
			&[
				"dependencies",
				"target",
				"cfg(windows)",
				"dependencies",
				"Beta",
				"path"
			]
		)
		.and_then(toml::Value::as_str),
		Some("../Beta")
	);

	let Permissions = Parsed
		.get("permission")
		.and_then(toml::Value::as_array)
		.expect("array of tables");

	assert_eq!(Permissions.len(), 2);

	let First_Allow = Parse::TOML::Get_Path::Fn(&Permissions[0], &["commands", "allow"])
		.and_then(toml::Value::as_array)
		.expect("allow list");

	let First_Allow: Vec<&str> =
		First_Allow.iter().filter_map(toml::Value::as_str).collect();

	assert_eq!(First_Allow, vec!["One", "Two"]);
}

use ::ValidateModel::Parse;
