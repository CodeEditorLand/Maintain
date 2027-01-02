//! # Validate::Check::Duplicate_Identity: generated identity tables carry one row per key
//!
//! ## Contract
//!
//! - The authored provider-registration family table
//!   (`Common::Provider::Registration::Rows`) MUST pass
//!   `Common::Provider::Registration::Validate` (no missing/duplicate family or
//!   name, no empty owner/storage/docs).
//! - Generated identity tables MUST carry unique identity values:
//!   - `Element/Common/TypeScript/Generated/ProviderRegistration/
//!     ProviderRegistration.ts`: one row per provider `Family`;
//!   - `Element/Common/TypeScript/Generated/ObjectOwnership.ts`: one row per
//!     ownership `Family` and one row per `DomPrefix`;
//!   - `Element/Sky/Source/Function/Generated/SkyChannels.ts`: one name per
//!     channel in the generated `SkyChannelNames` tuple;
//!   - `Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters/*.ts`: one row
//!     per `Key`, `Channel`, `SkyEvent` and `Relay` in every `Sky*Channels`
//!     table across the split family modules;
//!   - `Element/Wind/Source/IPC/Channel.Table.ts` and
//!     `Element/Wind/Source/IPC/SkyEvent.ts`: one row per canonical key and one
//!     row per wire value;
//!   - static Sky shell pages (`Element/Sky/Source/**/*.astro`): no duplicate
//!     `id` attribute within one document.
//! - `MUST` report every duplicate, not stop at the first.
//! - `MUST` be read-only: it reads the authored table and generated/static
//!   files; it never writes, builds or inspects a live DOM.
//!
//! ## Limits
//!
//! - The generated tables are parsed as line-oriented source text, not as
//!   TypeScript modules; a row split across unusual formatting is skipped.
//! - Runtime duplicate provider handles and live DOM ids remain covered by the
//!   packaged conformance probes (`conformance-dom-identity`,
//!   `conformance-language-providers`, `conformance-scm-git-changes`,
//!   `conformance-extension-roundtrip`) and the broker's own refusal tests.
//! - Static `.astro` ids are checked per document only; ids created by the
//!   stock workbench at runtime are outside this lexical scan.

/// Runs the duplicate identity validation checks.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("duplicate-identity");

	match Common::Provider::Registration::Validate() {
		Ok(()) => {
			Out.Pass(
				"provider-registration-table",
				&format!(
					"{} authored provider-registration family rows validate",
					Common::Provider::Registration::Rows.len()
				),
			)
		},

		Err(Cause) => Out.Error("provider-registration-table", &Cause),
	}

	Check_Table(
		&Root,
		&mut Out,
		"provider-registration-rows",
		"Element/Common/TypeScript/Generated/ProviderRegistration/ProviderRegistration.ts",
		"export const ProviderRegistrationRows",
		&["Family"],
	);

	Check_Table(
		&Root,
		&mut Out,
		"object-ownership-rows",
		"Element/Common/TypeScript/Generated/ObjectOwnership.ts",
		"export const ObjectOwnershipRows",
		&["Family", "DomPrefix"],
	);

	Check_Sky_Channels(&Root, &mut Out);

	Check_Bridge_Channels(&Root, &mut Out);

	Check_Object_Rows(
		&Root,
		&mut Out,
		"wind-channel-mirror",
		"Element/Wind/Source/IPC/Channel.Table.ts",
	);

	Check_Object_Rows(
		&Root,
		&mut Out,
		"wind-sky-event-mirror",
		"Element/Wind/Source/IPC/SkyEvent.ts",
	);

	Check_Shell_IDs(&Root, &mut Out);

	Out
}

/// Check one generated table's field values for duplicates.
fn Check_Table(
	Root: &std::path::Path,

	Out: &mut Report::Report,

	Check: &str,

	Path: &str,

	Marker: &str,

	Fields: &[&str],
) {
	let Text = match Hosted::Scan::File::Text(&Root.join(Path)) {
		Ok(Text) => Text,

		Err(Error) => {
			Out.Error(Check, &format!("{Path}: {Error}"));

			return;
		},
	};

	let Some(Body) = Table_Body(&Text, Marker) else {
		Out.Error(Check, &format!("{Path}: table `{Marker}` was not found"));

		return;
	};

	let mut Problems: Vec<String> = Vec::new();

	for Field in Fields {
		let Values = Field_Values(Body, Field);

		for Duplicate in Find_Duplicates(&Values) {
			Problems.push(format!(
				"{Path}: duplicate {Field} `{Duplicate}` in `{Marker}`"
			));
		}
	}

	if Problems.is_empty() {
		Out.Pass(Check, &format!("{Path}: `{Marker}` fields are unique"));
	} else {
		for Problem in &Problems {
			Out.Error(Check, Problem);
		}
	}
}

/// Check the generated Sky channel mirror's name tuple for duplicates.
fn Check_Sky_Channels(Root: &std::path::Path, Out: &mut Report::Report) {
	let Path = "Element/Sky/Source/Function/Generated/SkyChannels.ts";

	let Text = match Hosted::Scan::File::Text(&Root.join(Path)) {
		Ok(Text) => Text,

		Err(Error) => {
			Out.Error("sky-channels", &format!("{Path}: {Error}"));

			return;
		},
	};

	let Some(Body) = Literal_Body(&Text, "const SkyChannelNames = [") else {
		Out.Error(
			"sky-channels",
			&format!("{Path}: `const SkyChannelNames` was not found"),
		);

		return;
	};

	let Values = Quoted_Values(Body);

	let Problems: Vec<String> = Find_Duplicates(&Values)
		.into_iter()
		.map(|Duplicate| {
			format!("{Path}: duplicate Name `{Duplicate}` in `SkyChannelNames`")
		})
		.collect();

	if Problems.is_empty() {
		Out.Pass(
			"sky-channels",
			&format!("{Path}: `SkyChannelNames` names are unique"),
		);
	} else {
		for Problem in &Problems {
			Out.Error("sky-channels", Problem);
		}
	}
}

/// Body between a literal table opener and its closing `] as const;`.
///
/// The generated mirror keeps the opener, first value and closing bracket on
/// the same line when the owning template writes the placeholder inline, so
/// the end marker is found without requiring a leading newline.
fn Literal_Body<'a>(Text: &'a str, Marker: &str) -> Option<&'a str> {
	let Start = Text.find(Marker)?;

	let Rest = &Text[Start + Marker.len()..];

	let End = Rest.find("] as const;")?;

	Some(&Rest[..End])
}

/// Quoted string literal values of a plain string tuple body, in order.
fn Quoted_Values(Body: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Rest = Body;

	while let Some(Start) = Rest.find('"') {
		let After = &Rest[Start..];

		let mut Escaped = false;

		let mut End: Option<usize> = None;

		for (Index, Character) in After.char_indices().skip(1) {
			match Character {
				'\\' if !Escaped => Escaped = true,

				'"' if !Escaped => {
					End = Some(Index);

					break;
				},

				_ => Escaped = false,
			}
		}

		let Some(End) = End else {
			break;
		};

		let Literal = &After[..=End];

		if let Ok(Value) = serde_json::from_str::<String>(Literal) {
			Out.push(Value);
		}

		Rest = &After[End + 1..];
	}

	Out
}

/// Scan one generated bridge adapter file for channel-table identities.
fn Scan_Bridge_File(
	Root: &std::path::Path,

	File: &std::path::Path,
) -> (String, Result<usize, String>, Vec<String>) {
	let Path = File
		.strip_prefix(Root)
		.unwrap_or(File)
		.display()
		.to_string()
		.replace('\\', "/");

	let Text = match Hosted::Scan::File::Text(File) {
		Ok(Text) => Text,

		Err(Error) => {
			return (Path.clone(), Err(format!("{Path}: {Error}")), Vec::new());
		},
	};

	let Lines: Vec<&str> = Text.lines().collect();

	let mut Arrays = 0usize;

	let mut Problems: Vec<String> = Vec::new();

	let mut Index = 0usize;

	while Index < Lines.len() {
		let Line = Lines[Index].trim_start();

		if Line.starts_with("export const ")
			&& Line.contains("Channels: readonly SkyBridgeChannelRow[] = [")
		{
			let Name = Line["export const ".len()..]
				.split(':')
				.next()
				.unwrap_or("Channels")
				.trim();

			let mut Body = String::new();

			Index += 1;

			while Index < Lines.len() {
				if Lines[Index].trim_start().starts_with(']') {
					break;
				}

				Body.push_str(Lines[Index]);

				Body.push('\n');

				Index += 1;
			}

			Arrays += 1;

			for Field in ["Key", "Channel", "SkyEvent", "Relay"] {
				let Values = Field_Values(&Body, Field);

				for Duplicate in Find_Duplicates(&Values) {
					Problems.push(format!(
						"{Path}: duplicate {Field} `{Duplicate}` in `{Name}`"
					));
				}
			}
		}

		Index += 1;
	}

	(Path, Ok(Arrays), Problems)
}

/// Check every `Sky*Channels` table in the generated Sky bridge adapter family
/// modules.
fn Check_Bridge_Channels(Root: &std::path::Path, Out: &mut Report::Report) {
	let Directory = "Element/Sky/Source/Generated/Bridge/SkyBridgeAdapters";

	let Entries = match std::fs::read_dir(Root.join(Directory)) {
		Ok(Entries) => Entries,

		Err(Error) => {
			Out.Error("sky-bridge-channels", &format!("{Directory}: {Error}"));

			return;
		},
	};

	let mut Paths: Vec<std::path::PathBuf> = Entries
		.filter_map(|Each| Each.ok())
		.map(|Each| Each.path())
		.filter(|Each| {
			Each.extension().and_then(|Ext| Ext.to_str()) == Some("ts")
		})
		.collect();

	Paths.sort();

	// Each bridge adapter file is independent; scan concurrently on the shared
	// Maintain pool and fold in sorted path order below so read errors, array
	// counts and duplicate rows keep the sequential order.
	let Scans: Vec<(String, Result<usize, String>, Vec<String>)> =
		::Runtime::Pool::Ordered::Fn::Fn(&Paths, |File| {
			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(
				Scan_Bridge_File(Root, File),
			)
		})
		.unwrap_or_else(|_| {
			Paths.iter().map(|File| Scan_Bridge_File(Root, File)).collect()
		});

	let mut Arrays = 0usize;

	let mut Problems: Vec<String> = Vec::new();

	for (_, Outcome, File_Problems) in Scans {
		match Outcome {
			Ok(Count) => Arrays += Count,

			Err(Detail) => Out.Error("sky-bridge-channels", &Detail),
		}

		Problems.extend(File_Problems);
	}

	if Arrays == 0 {
		Out.Error(
			"sky-bridge-channels",
			&format!("{Directory}: no channel tables found"),
		);
	} else if Problems.is_empty() {
		Out.Pass(
			"sky-bridge-channels",
			&format!(
				"{Directory}: {Arrays} channel table(s) carry unique identities"
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("sky-bridge-channels", Problem);
		}
	}
}

/// Check one generated Wind object mirror's keys and wire values.
fn Check_Object_Rows(
	Root: &std::path::Path,

	Out: &mut Report::Report,

	Check: &str,

	Path: &str,
) {
	let Text = match Hosted::Scan::File::Text(&Root.join(Path)) {
		Ok(Text) => Text,

		Err(Error) => {
			Out.Error(Check, &format!("{Path}: {Error}"));

			return;
		},
	};

	let Some(Rows) =
		Parse_Object_Rows(&Text, "export default ({", "\n} as const)")
	else {
		Out.Error(
			Check,
			&format!("{Path}: generated object table was not found"),
		);

		return;
	};

	let Keys: Vec<String> = Rows.iter().map(|(Key, _)| Key.clone()).collect();

	let Values: Vec<String> =
		Rows.iter().map(|(_, Value)| Value.clone()).collect();

	let mut Problems: Vec<String> = Vec::new();

	for Duplicate in Find_Duplicates(&Keys) {
		Problems.push(format!("{Path}: duplicate key `{Duplicate}`"));
	}

	for Duplicate in Find_Duplicates(&Values) {
		Problems.push(format!("{Path}: duplicate wire value `{Duplicate}`"));
	}

	if Problems.is_empty() {
		Out.Pass(
			Check,
			&format!(
				"{Path}: {} row(s) carry unique keys and wire values",
				Rows.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error(Check, Problem);
		}
	}
}

/// Check static Sky shell pages for duplicate `id` attributes within one file.
fn Check_Shell_IDs(Root: &std::path::Path, Out: &mut Report::Report) {
	let Walk_Options = Walk_Options {
		Extensions: Some(&[".astro"]),

		Ignore_Directories: &[
			"Target",
			"target",
			"node_modules",
			"Generated",
			"generated",
			"Documentation",
			"dist",
			".git",
		],

		Ignore_File: None,

		Max_Bytes: None,
	};

	let Start = Root.join("Element/Sky/Source");

	let Files: Vec<(String, std::path::PathBuf)> = Walk(&Start, &Walk_Options)
		.into_iter()
		.map(|File| (Relative_To(Root, &File), File))
		.filter(|(Relative, _)| !::Boundary::Test_Path::Fn(Relative))
		.collect();

	// Each static document's DOM-id scan is independent; scan concurrently on
	// the shared Maintain pool and fold in walk order below so the scanned
	// count and duplicate rows keep the sequential order.
	let Scans: Vec<Option<Vec<String>>> =
		::Runtime::Pool::Ordered::Fn::Fn(&Files, |(Relative, File)| {
			let Scan: Option<Vec<String>> = match Hosted::Scan::File::Text(File)
			{
				Ok(Text) => {
					let IDs = Attribute_Values(&Text, "id");

					Some(
						Find_Duplicates(&IDs)
							.into_iter()
							.map(|Duplicate| {
								format!(
									"{Relative}: duplicate static DOM id `{Duplicate}`"
								)
							})
							.collect(),
					)
				},

				Err(_) => None,
			};

			Ok::<_, ::Generator::Runtime::Error::RuntimeErrorEnum>(Scan)
		})
		.unwrap_or_else(|_| {
			Files
				.iter()
				.map(|(Relative, File)| {
					match Hosted::Scan::File::Text(File) {
						Ok(Text) => {
							let IDs = Attribute_Values(&Text, "id");

							Some(
								Find_Duplicates(&IDs)
									.into_iter()
									.map(|Duplicate| {
										format!(
											"{Relative}: duplicate static DOM id `{Duplicate}`"
										)
									})
									.collect(),
							)
						},

						Err(_) => None,
					}
				})
				.collect()
		});

	let mut Problems: Vec<String> = Vec::new();

	let mut Scanned = 0usize;

	for Scan in Scans {
		let Some(Local) = Scan else {
			continue;
		};

		Scanned += 1;

		Problems.extend(Local);
	}

	if Problems.is_empty() {
		Out.Pass(
			"dom-shell-ids",
			&format!("{Scanned} static Sky document(s) carry unique DOM ids"),
		);
	} else {
		for Problem in &Problems {
			Out.Error("dom-shell-ids", Problem);
		}
	}
}

/// Body of a generated `export const ... = [ ... ]` table.
fn Table_Body<'a>(Text: &'a str, Marker: &str) -> Option<&'a str> {
	let Start = Text.find(Marker)?;

	let After = &Text[Start + Marker.len()..];

	let Body_Start = Start + Marker.len() + After.find("= [")? + "= [".len();

	let Rest = &Text[Body_Start..];

	let End = Rest.find("\n]")?;

	Some(&Rest[..End])
}

/// Values of `Field: "..."` (or `"Field": "..."`) occurrences in one table
/// body.
fn Field_Values(Body: &str, Field: &str) -> Vec<String> {
	let Plain = format!("{Field}: \"");

	let Quoted = format!("\"{Field}\": \"");

	let mut Out: Vec<String> = Vec::new();

	for Line in Body.lines() {
		for Prefix in [&Plain, &Quoted] {
			if let Some(At) = Line.find(Prefix.as_str()) {
				let Rest = &Line[At + Prefix.len()..];

				if let Some(End) = Rest.find('"') {
					Out.push(Rest[..End].to_string());
				}

				break;
			}
		}
	}

	Out
}

/// Parse a generated `Key: "Value"` object table between two markers.
fn Parse_Object_Rows(
	Text: &str,

	Marker: &str,

	Close: &str,
) -> Option<Vec<(String, String)>> {
	let Start = Text.find(Marker)? + Marker.len();

	let End = Text[Start..].find(Close)? + Start;

	let Body = &Text[Start..End];

	let mut Out: Vec<(String, String)> = Vec::new();

	for Line in Body.lines() {
		let Trim = Line.trim().trim_end_matches(',');

		let Some((Key, Value)) = Trim.split_once(": \"") else {
			continue;
		};

		let Some(Value) = Value.strip_suffix('"') else {
			continue;
		};

		if Key.is_empty()
			|| Key.contains(' ')
			|| Key.contains('"')
			|| Key.contains('/')
		{
			continue;
		}

		Out.push((Key.to_string(), Value.to_string()));
	}

	Some(Out)
}

/// Values of one `Attribute="..."` or `Attribute='...'` attribute in a
/// document.
fn Attribute_Values(Text: &str, Attribute: &str) -> Vec<String> {
	let Double = format!("{Attribute}=\"");

	let Single = format!("{Attribute}='");

	let mut Out: Vec<String> = Vec::new();

	for Line in Text.lines() {
		for (Prefix, Quote) in [(&Double, '"'), (&Single, '\'')] {
			let mut Search_From = 0usize;

			while let Some(Relative) = Line[Search_From..].find(Prefix.as_str())
			{
				let At = Search_From + Relative;

				if matches!(
					Line[..At].chars().next_back(),
					None | Some(' ') | Some('\t') | Some('<')
				) {
					let After = &Line[At + Prefix.len()..];

					if let Some(End) = After.find(Quote) {
						Out.push(After[..End].to_string());
					}
				}

				Search_From = At + Prefix.len();
			}
		}
	}

	Out
}

/// Sorted duplicate values with their occurrence counts.
fn Find_Duplicates(Values: &[String]) -> Vec<String> {
	let mut Counts: BBTreeMap<String, usize> = BBTreeMap::new();

	for Value in Values {
		*Counts.entry(Value.clone()).or_insert(0) += 1;
	}

	Counts
		.into_iter()
		.filter(|(_, Count)| *Count > 1)
		.map(|(Value, Count)| format!("{Value} (x{Count})"))
		.collect()
}

#[cfg(test)]
mod Tests {
	use bbtree::unsync::BBTreeMap;

	use super::{
		Attribute_Values,
		Field_Values,
		Find_Duplicates,
		Parse_Object_Rows,
		Table_Body,
	};

	#[test]
	fn FindDuplicatesReportsEveryRepeatedValue() {
		let Values = vec![
			String::from("alpha"),
			String::from("beta"),
			String::from("alpha"),
			String::from("beta"),
			String::from("gamma"),
		];

		assert_eq!(
			Find_Duplicates(&Values),
			vec![String::from("alpha (x2)"), String::from("beta (x2)")]
		);
	}

	#[test]
	fn TableBodyReadsGeneratedRows() {
		let Body = Table_Body("export const Rows: readonly Row[] = [\n\t{ Family: \"alpha\" },\n\t{ Family: \"beta\" }\n];\n", "export const Rows").expect("table body");

		assert_eq!(
			Field_Values(Body, "Family"),
			vec![String::from("alpha"), String::from("beta")]
		);
	}

	#[test]
	fn ObjectRowsReadKeysAndWireValues() {
		let Rows =
			Parse_Object_Rows("export default ({\n\tAlpha: \"alpha:wire\",\n\tBeta: \"beta:wire\"\n} as const) satisfies Readonly<Record<string, string>>;", "export default ({", "\n} as const)")
				.expect("object rows");

		assert_eq!(Rows.len(), 2);

		assert_eq!(Rows[0].0, "Alpha");

		assert_eq!(Rows[0].1, "alpha:wire");
	}

	#[test]
	fn AttributeValuesReadBothQuoteStyles() {
		assert_eq!(
			Attribute_Values(
				"<div id=\"alpha\"></div>\n<span id='beta'></span>",
				"id"
			),
			vec![String::from("alpha"), String::from("beta")]
		);
	}
}

use bbtree::unsync::BBTreeMap;
use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
