//! # Template::EnvironmentLayerDescriptor::Validate: descriptor invariants before any projection
//!
//! ## Contract
//!
//! - `Fn() -> Result<(), String>`: validates the one environment vocabulary
//!   first (`Hosted::Environment::Vocabulary::Validate`), then refuses a
//!   descriptor whose layer files are not `.env.Land*` files, repeat a file or
//!   `.Sample` file, repeat an entry key inside a layer, carry an invalid
//!   environment identifier or a newline in a value, or whose active entry key
//!   is not classified by `Hosted::Environment::Vocabulary::Known`.
//! - Refuses an inventory layout with a duplicate layer name, an empty comment
//!   block, a layer with no `External_Rows()` rows, or an `External_Rows()` row
//!   naming an undeclared layer; refuses a duplicate or self-referential
//!   profile alias and a duplicate, empty or non-underscore-terminated
//!   environment prefix.
//! - `MUST` run before every projection (`Project::Fn` calls it first) so an
//!   inconsistent descriptor is refused instead of overwriting the generated
//!   files.
//!
//! ## Limits
//!
//! - Pure descriptor invariants plus the vocabulary invariants; it does not
//!   read the filesystem, the process environment or land-config.json.

/// Validate the one authored environment-layer descriptor and vocabulary.
///
/// # Errors
///
/// Returns the first violated descriptor invariant as a message.
pub fn Fn() -> Result<(), String> {
	Hosted::Environment::Vocabulary::Validate()?;

	Check(
		super::Source::Layers::Table::Fn(),
		super::Source::Inventory::Fn(),
		super::Source::Profile_Aliases::Fn(),
		super::Source::Environment_Prefixes::Fn(),
	)
}

/// Validate one environment-layer descriptor slice set. The authored source is
/// the only production caller; negative controls pass mutated slices.
///
/// # Errors
///
/// Returns the first violated descriptor invariant as a message.
pub fn Check(
	Layers: &[super::Model::Layer],

	Inventory: &[super::Model::Inventory_Layer],

	Profile_Aliases: &[(&'static str, &'static str)],

	Environment_Prefixes: &[(&'static str, &'static str)],
) -> Result<(), String> {
	let mut Files: BBTreeSet<String> = BBTreeSet::new();

	for Layer in Layers {
		if !Layer.File.starts_with(".env.Land") {
			return Err(format!(
				"environment layer descriptor: layer file `{}` is not a `.env.Land*` file",
				Layer.File
			));
		}

		if !Files.insert(Layer.File.to_string()) {
			return Err(format!(
				"environment layer descriptor: layer file `{}` is declared twice",
				Layer.File
			));
		}

		let mut Keys: BBTreeSet<&str> = BBTreeSet::new();

		for Chunk in Layer.Chunks {
			let super::Model::Chunk::Entry { Key, Value, Active } = Chunk
			else {
				continue;
			};

			if !Identifier(Key) {
				return Err(format!(
					"environment layer descriptor: `{}` declares invalid key `{Key}`",
					Layer.File
				));
			}

			if Value.contains('\n') || Value.contains('\r') {
				return Err(format!(
					"environment layer descriptor: `{}` key `{Key}` has a multi-line value",
					Layer.File
				));
			}

			if !Keys.insert(*Key) {
				return Err(format!(
					"environment layer descriptor: `{}` declares key `{Key}` more than once",
					Layer.File
				));
			}

			if *Active && !Hosted::Environment::Vocabulary::Known(*Key) {
				return Err(format!(
					"environment layer descriptor: `{}` active key `{Key}` is not classified by Hosted::Environment::Vocabulary",
					Layer.File
				));
			}
		}

		match Layer.Sample {
			super::Model::Sample::Absent => {},

			super::Model::Sample::Same | super::Model::Sample::Own(_) => {
				let Sample_File = format!("{}.Sample", Layer.File);

				if !Files.insert(Sample_File.clone()) {
					return Err(format!(
						"environment layer descriptor: sample file `{Sample_File}` is declared twice"
					));
				}
			},
		}
	}

	let mut Layers: BBTreeSet<&str> = BBTreeSet::new();

	for Layer in Inventory {
		if Layer.Name.is_empty() || !Layers.insert(Layer.Name) {
			return Err(format!(
				"environment layer descriptor: inventory layer `{}` is empty or duplicated",
				Layer.Name
			));
		}

		if Layer.Comment.trim().is_empty() {
			return Err(format!(
				"environment layer descriptor: inventory layer `{}` has no comment block",
				Layer.Name
			));
		}

		if !Hosted::Environment::Vocabulary::External_Rows()
			.iter()
			.any(|Each| Each.Layer == Layer.Name)
		{
			return Err(format!(
				"environment layer descriptor: inventory layer `{}` has no vocabulary rows",
				Layer.Name
			));
		}
	}

	for Row in Hosted::Environment::Vocabulary::External_Rows() {
		if !Layers.contains(Row.Layer) {
			return Err(format!(
				"environment layer descriptor: vocabulary row `{}` names undeclared inventory layer `{}`",
				Row.Name, Row.Layer
			));
		}
	}

	let mut Aliases: BBTreeSet<&str> = BBTreeSet::new();

	for (Alias, Target) in Profile_Aliases {
		if Alias.is_empty() || Target.is_empty() || Alias == Target {
			return Err(format!(
				"environment layer descriptor: profile alias `{Alias}` -> `{Target}` is invalid"
			));
		}

		if !Aliases.insert(Alias) {
			return Err(format!(
				"environment layer descriptor: profile alias `{Alias}` is declared twice"
			));
		}
	}

	let mut Prefixes: BBTreeSet<&str> = BBTreeSet::new();

	for (Crate, Prefix) in Environment_Prefixes {
		if Crate.is_empty() || Prefix.is_empty() || !Prefix.ends_with('_') {
			return Err(format!(
				"environment layer descriptor: environment prefix `{Crate}` -> `{Prefix}` is invalid"
			));
		}

		if !Prefixes.insert(Crate) {
			return Err(format!(
				"environment layer descriptor: environment prefix `{Crate}` is declared twice"
			));
		}
	}

	Ok(())
}

/// Validate that `turbo.json` covers every projected env layer file and every
/// vocabulary name.
///
/// # Errors
///
/// Returns a message naming the missing `globalDependencies` patterns or
/// `globalEnv` names.
pub fn Turbo(LandRoot: &Path) -> Result<(), String> {
	let At = LandRoot.join("turbo.json");

	let Text = Hosted::Scan::File::Text(&At)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?
		.to_string();

	let Value: serde_json::Value = serde_json::from_str(&Text)
		.map_err(|Cause| format!("{}: {Cause}", At.display()))?;

	let Strings = |Key: &str| -> Vec<String> {
		Value
			.get(Key)
			.and_then(serde_json::Value::as_array)
			.map(|Items| {
				Items
					.iter()
					.filter_map(|Each| Each.as_str().map(String::from))
					.collect()
			})
			.unwrap_or_default()
	};

	let Dependencies = Strings("globalDependencies");

	let Environment = Strings("globalEnv");

	let Layers = super::Source::Layers::Table::Fn();

	let mut Missing_Dependencies: Vec<String> = Vec::new();

	for Layer in Layers {
		let mut Required = vec![Layer.File.to_string()];

		if !matches!(Layer.Sample, super::Model::Sample::Absent) {
			Required.push(format!("{}.Sample", Layer.File));
		}

		for Path in Required {
			if !Covered(&Dependencies, &Path)
				&& !Missing_Dependencies.contains(&Path)
			{
				Missing_Dependencies.push(Path);
			}
		}
	}

	if !Covered(&Dependencies, ".env.Land*") {
		Missing_Dependencies.push(String::from(".env.Land*"));
	}

	let mut Required_Keys: Vec<String> = Vec::new();

	for Layer in Layers {
		for Chunk in Layer.Chunks {
			if let super::Model::Chunk::Entry { Key, Active: true, .. } = Chunk
			{
				let Name = Key.to_string();

				if !Required_Keys.contains(&Name) {
					Required_Keys.push(Name);
				}
			}
		}
	}

	for Row in Hosted::Environment::Vocabulary::External_Rows() {
		let Name = Row.Name.to_string();

		if !Required_Keys.contains(&Name) {
			Required_Keys.push(Name);
		}
	}

	for Row in Hosted::Environment::Vocabulary::Derived_Rows() {
		let Name = Row.Name.to_string();

		if !Required_Keys.contains(&Name) {
			Required_Keys.push(Name);
		}
	}

	let Missing_Keys: Vec<String> = Required_Keys
		.into_iter()
		.filter(|Each| !Covered(&Environment, Each))
		.collect();

	if Missing_Dependencies.is_empty() && Missing_Keys.is_empty() {
		return Ok(());
	}

	let mut Message = String::from(
		"environment layer descriptor: turbo.json does not cover the descriptor",
	);

	if !Missing_Dependencies.is_empty() {
		Message.push_str(&format!(
			"; missing globalDependencies: {}",
			Missing_Dependencies.join(", ")
		));
	}

	if !Missing_Keys.is_empty() {
		Message.push_str(&format!(
			"; missing globalEnv: {}",
			Missing_Keys.join(", ")
		));
	}

	Message.push_str(
		"; update turbo.json from Template::EnvironmentLayerDescriptor and Hosted::Environment::Vocabulary",
	);

	Err(Message)
}

fn Covered(Patterns: &[String], Name: &str) -> bool {
	Patterns.iter().any(|Each| {
		Each == Name
			|| (Each.ends_with('*')
				&& Name.starts_with(&Each[..Each.len() - 1]))
	})
}

fn Identifier(Value: &str) -> bool {
	let mut Chars = Value.chars();

	match Chars.next() {
		Some(First) if First == '_' || First.is_ascii_alphabetic() => {
			Chars.all(|Each| Each == '_' || Each.is_ascii_alphanumeric())
		},

		_ => false,
	}
}

use std::path::Path;

use bbtree::unsync::BBTreeSet;
