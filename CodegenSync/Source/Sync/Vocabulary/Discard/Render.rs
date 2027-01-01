//! # CodegenSync::Sync::Vocabulary::Discard::Render: render the discard vocabulary as a typed Rust table
//!
//! ## Contract
//!
//! - `Fn(Found:&[Record::ProjectRecordRow]) -> Type<String>`: render the discard
//!   vocabulary as a typed Rust table with `SOURCE`, `COUNT`, `Row` and
//!   `REASONS`, sorted by (Reason, File), with every string literal body
//!   escaped through `Hosted::Escape::Rust::Fn`.
//! - The rows are packed once into one shared `STRINGS` pool and two `u16`
//!   columns; `COLUMNS` names each struct field's column and the `const fn`
//!   `Build_Reasons` decodes `REASONS`, so no per-row struct literal repeats
//!   a string.
//! - `MUST NOT` write; the caller owns the dry-run and write decision.

/// Render the discard vocabulary as a typed Rust table.
pub fn Fn(Found:&[Record::ProjectRecordRow]) -> ErrorResultType<String> {
	let mut Text = String::new();

	Text.push_str(
		"// One typed discard reason row per intentional null acknowledgement in the Mountain IPC handler tree.\n",
	);

	Text.push_str("// Do not edit by hand; run `Maintain Codegen Sync`.\n\n");

	let _ = write!(
		Text,
		"/// The generator that wrote this table.\npub const SOURCE: &str = {};\n\n",
		RustString(super::Constants::Producer::Const),
	);

	let _ = write!(
		Text,
		"/// Number of acknowledgement rows.\npub const COUNT: usize = {}usize;\n\n",
		Found.len(),
	);

	Text.push_str(
		"/// One intentional null acknowledgement row.\n#[allow(non_snake_case)]\n#[derive(Clone, Copy, Debug)]\npub struct Row {\n",
	);

	Text.push_str("\t/// The reason literal text passed to `Reason::New`.\n\tpub Reason: &'static str,\n\n");

	Text.push_str("\t/// The source file path relative to the Land root.\n\tpub File: &'static str,\n}\n\n");

	let mut Pool:Vec<&str> = Vec::new();

	let mut Reasons:Vec<u16> = Vec::new();

	let mut Files:Vec<u16> = Vec::new();

	for Each in Found {
		Reasons.push(Intern(&mut Pool, &Each.Reason));

		Files.push(Intern(&mut Pool, &Each.File));
	}

	Text.push_str(
		"/// Shared discard string pool.\nconst STRINGS: &[&'static str] = &[\n",
	);

	for Value in &Pool {
		let _ = write!(Text, "\t{},\n", RustString(Value));
	}

	Text.push_str("];\n\n");

	for (Name, Values) in [("REASON", &Reasons), ("FILE", &Files)] {
		let _ = write!(
			Text,
			"/// Packed column {Name} in row order.\nconst {Name}: &[u16] = &[\n"
		);

		for Chunk in Values.chunks(16) {
			let Line:Vec<String> =
				Chunk.iter().map(|Each| Each.to_string()).collect();

			let _ = write!(Text, "\t{},\n", Line.join(", "));
		}

		Text.push_str("];\n\n");
	}

	Text.push_str("/// Maps each Row field to its packed column, in struct field order.\nconst COLUMNS: &[(&str, &[u16])] = &[\n");

	Text.push_str("\t(\"Reason\", REASON),\n\t(\"File\", FILE),\n");

	Text.push_str("];\n\n");

	Text.push_str("const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let _ = write!(
		Text,
		"const fn Build_Reasons() -> [Row; {}] {{\n\tlet mut Rows: [Row; {}] = [Row {{\n\t\tReason: \"\",\n\t\tFile: \"\",\n\t}}; {}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {} {{\n\t\tRows[Index] = Row {{\n\t\t\tReason: Text(STRINGS, REASON, Index),\n\t\t\tFile: Text(STRINGS, FILE, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n",
		Found.len(),
		Found.len(),
		Found.len(),
		Found.len()
	);

	Text.push_str(
		"/// Every acknowledgement row, sorted by (Reason, File).\npub const REASONS: &[Row] = &Build_Reasons();\n",
	);

	Text.push_str(&Containers());

	Ok(Text)
}

/// Render the canonical Container projection of the discard vocabulary rows.
fn Containers() -> String {
	let mut Text = String::new();

	Text.push_str(r##"
/// Canonical Container projection of every discard vocabulary row.
pub mod Containers {
	use Common::Notice::{
		AbilityFields, Channel, ContainerMeasure, ContextFields, LayoutFields, Link,
		LinkFields, NoFacets, Notice, NoticeStatus, OriginFields, References, RuleFields,
		ShapeFields, StoreFields, ViewFields, WireFields,
	};

	/// Typed Body of one discard vocabulary Container row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Body {
		pub Reason:String,
		pub File:String,
	}

	/// Container subject Kind of one discard vocabulary row.
	#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
	pub struct DiscardVocabularySubject;

	impl Common::Notice::Kind for DiscardVocabularySubject {
		type Body = Body;
		type Status = NoticeStatus::Enum;
		type Authority = String;
		type Rule = RuleFields;
		type Origin = OriginFields;
		type Measure = ContainerMeasure;
		type Context = ContextFields;
		type Link = LinkFields;
		type Ability = AbilityFields;
		type View = ViewFields;
		type Store = StoreFields;
		type Layout = LayoutFields;
		type Wire = WireFields;
		type Shape = ShapeFields;
		type Channel = Channel;
		type Facets = NoFacets;
		const Name:&'static str = "DiscardVocabulary";
	}

	/// One discard vocabulary Container row: `Notice<DiscardVocabularySubject>`.
	pub type DiscardNotice = Notice<DiscardVocabularySubject>;

	/// Every discard vocabulary row as a canonical Container row.
	pub fn Rows() -> Vec<DiscardNotice> {
		super::REASONS
			.iter()
			.map(|Each| {
				DiscardNotice::From_Parts(
					format!("Discard:{}:{}", Each.Reason, Each.File),
					Body { Reason:Each.Reason.to_string(), File:Each.File.to_string() },
					NoticeStatus::Enum::Declared,
					String::from("DiscardVocabulary"),
					RuleFields::default(),
					OriginFields {
						Generator:String::from("Maintain.Codegen.Sync"),
						Upstream_Version:String::from("discard-vocabulary/1"),
						Upstream_Digest:String::new(),
						Certificate:String::new(),
						Source:String::from("Element/Mountain/Configuration/Source/IPC/Generated/DiscardVocabulary.rs"),
					},
					ContainerMeasure::default(),
					ContextFields::default(),
					LinkFields::default(),
					AbilityFields::default(),
					ViewFields::default(),
					StoreFields::default(),
					LayoutFields::default(),
					WireFields::default(),
					ShapeFields::default(),
					Channel::default(),
					NoFacets,
				)
			})
			.collect()
	}

	/// Every `References` Link from a discard row to its source file identity.
	pub fn References_Links() -> Vec<Link<References>> {
		Rows()
			.iter()
			.map(|Row| Link::<References>::New(Row.NoticeID.clone(), format!("File:{}", Row.Body.File), String::from("file")))
			.collect()
	}
}
"##);

	Text
}

/// Quote and escape one Rust string literal.
fn RustString(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern<'a>(Pool:&mut Vec<&'a str>, Value:&'a str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| *Each == Value) {
		return Index as u16;
	}

	Pool.push(Value);

	(Pool.len() - 1) as u16
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Row(Reason:&str, File:&str) -> Record::ProjectRecordRow {
		Record::ProjectRecordRow {
			Reason:Reason.to_string(),

			File:File.to_string(),
		}
	}

	#[test]
	fn Renders_Compact_Pooled_Discard_Rows() {
		let Found = vec![
			Row("Alpha:One", "Element/Mountain/Alpha.rs"),
			Row("Alpha:One", "Element/Mountain/Beta.rs"),
			Row("Gamma:Two", "Element/Mountain/Alpha.rs"),
		];

		let Text = Fn(&Found).expect("discard render");

		assert!(Text.contains("pub const COUNT: usize = 3usize;"));

		assert!(Text.contains("const STRINGS: &[&'static str] = &["));

		assert!(Text.contains("const COLUMNS: &[(&str, &[u16])] = &["));

		assert!(Text.contains("const fn Build_Reasons() -> [Row; 3] {"));

		assert!(Text.contains("pub const REASONS: &[Row] = &Build_Reasons();"));

		assert!(!Text.contains("Row { Reason: \""));

		assert_eq!(Text.matches("\t\"Alpha:One\",\n").count(), 1);

		assert_eq!(
			Text.matches("\t\"Element/Mountain/Alpha.rs\",\n").count(),
			1
		);

		assert_eq!(
			Decode(&Text),
			vec![
				("Alpha:One", "Element/Mountain/Alpha.rs"),
				("Alpha:One", "Element/Mountain/Beta.rs"),
				("Gamma:Two", "Element/Mountain/Alpha.rs"),
			]
		);
	}

	/// Decode the compact table back into `(Reason, File)` rows.
	fn Decode(Text:&str) -> Vec<(String, String)> {
		let Between = |Start:&str, End:&str| -> String {
			let From = Text.find(Start).expect("start marker") + Start.len();

			let Rest = &Text[From..];

			let To = Rest.find(End).expect("end marker");

			Rest[..To].to_string()
		};

		let Strings:Vec<String> = Between(
			"const STRINGS: &[&'static str] = &[",
			"];",
		)
		.lines()
		.map(str::trim)
		.filter(|Line| !Line.is_empty())
		.map(|Line| {
			serde_json::from_str::<String>(Line.trim_end_matches(','))
				.expect("pool string")
		})
		.collect();

		let Column = |Name:&str| -> Vec<usize> {
			Between(&format!("const {Name}: &[u16] = &["), "];")
				.split(|Character:char| !Character.is_ascii_digit())
				.filter(|Part| !Part.is_empty())
				.map(|Part| Part.parse::<usize>().expect("column index"))
				.collect()
		};

		let Reasons = Column("REASON");

		let Files = Column("FILE");

		Reasons
			.iter()
			.zip(Files.iter())
			.map(|(Reason, File)| {
				(Strings[*Reason].clone(), Strings[*File].clone())
			})
			.collect()
	}
}

use std::fmt::Write as _;

use ::DeriveDiscard::Discard::Project::Record;
use ::Generator::Runtime::Error::Result::ErrorResultType;
