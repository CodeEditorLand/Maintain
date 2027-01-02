//! # Template::EnvironmentLayerDescriptor::Render: render the layered env files and land-config blocks
//!
//! ## Contract
//!
//! - `Chunks(&[Chunk]) -> String`: renders each `Text` chunk followed by a
//!   newline and each `Entry` as `Key=Value` (or `#Key=Value` when inactive)
//!   followed by a newline, so the result is byte-identical to the authored
//!   environment file it replaces.
//! - `Layer(&Layer) -> String` / `Sample(&Layer) -> Option<String>`: render one
//!   layer's dev file and its `.Sample` fallback (`None` for `Sample::Absent`;
//!   `Same` renders the dev chunks).
//! - `Inventory() -> String`: render the interior of the land-config
//!   `environment_variables` object: each `Source::Inventory::Fn()` layer comment
//!   block and key, with the `Hosted::Environment::Vocabulary::External_Rows()`
//!   rows whose `Layer` matches rendered under it in vocabulary order, fields
//!   in canonical order, tab indentation, arrays wrapped past the 80-column
//!   budget, ending with a newline.
//! - `Gitignore() -> String`: render the `.gitignore` generated-region body:
//!   one line per dev layer whose `Sample` is not `Absent`, so every generated
//!   local override stays ignored.
//! - `Profile_Aliases() -> String` / `Environment_Prefixes() -> String`: render
//!   the interior of the land-config `profile_aliases` and `env_prefixes`
//!   objects ending with a newline.
//! - `MUST` derive every byte from `Source` and
//!   `Hosted::Environment::Vocabulary`; no variable name, value, alias or
//!   description is repeated here.
//!
//! ## Limits
//!
//! - Rendering only; it does not validate the descriptor (that is
//!   `Validate::Fn`) or write files (that is `Project::Fn`).

/// Render one chunk list as the exact file text.
pub fn Chunks(Chunks: &[super::Model::Chunk]) -> String {
	let mut Out = String::new();

	for Each in Chunks {
		match Each {
			super::Model::Chunk::Text(Text) => {
				Out.push_str(Text);

				Out.push('\n');
			},

			super::Model::Chunk::Entry { Key, Value, Active } => {
				if !*Active {
					Out.push('#');
				}

				Out.push_str(Key);

				Out.push('=');

				Out.push_str(Value);

				Out.push('\n');
			},
		}
	}

	Out
}

/// Render the dev file of one layer.
pub fn Layer(Layer: &super::Model::Layer) -> String { Chunks(Layer.Chunks) }

/// Render the `.Sample` fallback of one layer, when the descriptor declares
/// one.
pub fn Sample(Layer: &super::Model::Layer) -> Option<String> {
	match Layer.Sample {
		super::Model::Sample::Same => Some(Chunks(Layer.Chunks)),

		super::Model::Sample::Own(Own) => Some(Chunks(Own)),

		super::Model::Sample::Absent => None,
	}
}

/// Render the interior of the land-config `environment_variables` object.
pub fn Inventory() -> String {
	let Layers = super::Source::Inventory::Fn();

	let Rows = Hosted::Environment::Vocabulary::External_Rows();

	let mut Out = String::new();

	for (Layer_Index, Each) in Layers.iter().enumerate() {
		if Layer_Index > 0 {
			Out.push_str(",\n");
		}

		Out.push_str(Each.Comment);

		Out.push('\n');

		let _ = write!(Out, "\t\t\"{}\": {{\n", Each.Name);

		let mut Entry_Index = 0usize;

		for Row in Rows.iter().filter(|Row| Row.Layer == Each.Name) {
			if Entry_Index > 0 {
				Out.push_str(",\n");
			}

			let _ = write!(Out, "\t\t\t\"{}\": {{\n", Row.Name);

			Out.push_str(&Fields(Row));

			Out.push_str("\n\t\t\t}");

			Entry_Index += 1;
		}

		Out.push_str("\n\t\t}");
	}

	Out.push('\n');

	Out
}

/// Render the `.gitignore` generated-region body: every dev layer with a
/// `.Sample` fallback.
pub fn Gitignore() -> String {
	let mut Out = String::new();

	for Layer in super::Source::Layers::Table::Fn() {
		if matches!(Layer.Sample, super::Model::Sample::Absent) {
			continue;
		}

		Out.push_str(Layer.File);

		Out.push('\n');
	}

	Out
}

/// Render the interior of the land-config `profile_aliases` object.
pub fn Profile_Aliases() -> String {
	Pairs(super::Source::Profile_Aliases::Fn(), 3)
}

/// Render the interior of the land-config `env_prefixes` object.
pub fn Environment_Prefixes() -> String {
	Pairs(super::Source::Environment_Prefixes::Fn(), 2)
}

fn Pairs(Rows: &[(&'static str, &'static str)], Indent: usize) -> String {
	let mut Out = String::new();

	for (Index, (Name, Value)) in Rows.iter().enumerate() {
		for _ in 0..Indent {
			Out.push('\t');
		}

		let _ = write!(Out, "\"{Name}\": \"{Value}\"");

		if Index + 1 < Rows.len() {
			Out.push(',');
		}

		Out.push('\n');
	}

	Out
}

fn Fields(Entry: &Hosted::Environment::Vocabulary::External_Row) -> String {
	let mut Parts: Vec<String> = Vec::new();

	if let Some(Value) = Entry.Config_Path {
		Parts.push(format!("\t\t\t\t\"config_path\": {}", Quote(Value)));
	}

	if let Some(Value) = Entry.Default {
		Parts.push(format!("\t\t\t\t\"default\": {}", Quote(Value)));
	}

	Parts
		.push(format!("\t\t\t\t\"description\": {}", Quote(Entry.Description)));

	if Entry.Sensitive {
		Parts.push(String::from("\t\t\t\t\"sensitive\": true"));
	}

	Parts.push(format!("\t\t\t\t\"type\": {}", Quote(Entry.Kind)));

	if !Entry.Values.is_empty() {
		let Inline = format!(
			"\t\t\t\t\"values\": [{}]",
			Entry
				.Values
				.iter()
				.map(|Each| Quote(Each))
				.collect::<Vec<String>>()
				.join(", ")
		);

		if Width(&Inline) <= 80 {
			Parts.push(Inline);
		} else {
			let mut Block = String::from("\t\t\t\t\"values\": [");

			for (Index, Value) in Entry.Values.iter().enumerate() {
				Block.push_str("\n\t\t\t\t\t");

				Block.push_str(&Quote(Value));

				if Index + 1 < Entry.Values.len() {
					Block.push(',');
				}
			}

			Block.push_str("\n\t\t\t\t]");

			Parts.push(Block);
		}
	}

	Parts.join(",\n")
}

fn Width(Text: &str) -> usize {
	Text.chars()
		.map(|Each| {
			match Each {
				'\t' => 4,

				_ => 1,
			}
		})
		.sum()
}

fn Quote(Value: &str) -> String {
	let mut Out = String::with_capacity(Value.len() + 2);

	Out.push('"');

	for Each in Value.chars() {
		match Each {
			'"' => Out.push_str("\\\""),

			'\\' => Out.push_str("\\\\"),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Other if (Other as u32) < 0x20 => {
				let _ = write!(Out, "\\u{:04x}", Other as u32);
			},

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}

use std::fmt::Write as _;
