//! # Validate::Check::Duplicate_Identity: generated provider-registration, ownership and static DOM identity tables carry one row per key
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
//!   - static Sky shell pages (`Element/Sky/Source/**/*.astro`): no duplicate
//!     `id` attribute within one document.
//! - IPC channel, SkyEvent and dispatch wire identity is owned by the single
//!   canonical `Common::IPC::Descriptor` table and its projection freshness;
//!   this validator no longer scans legacy channel/SkyEvent mirrors.
//! - `MUST` report every duplicate, not stop at the first.
//! - `MUST` be read-only: it reads the authored table and generated/static
//!   files; it never writes, builds or inspects a live DOM.
//!
//! ## Limits
//!
//! - The generated tables are parsed through the shared OXC boundary
//!   (`Syntactic::TypeScript::Parse`/AST): array-literal rows read each field
//!   from the row object literals, and the column-mapped
//!   `ProviderRegistrationRows` reads the `Family` column from its
//!   `ProviderRegistrationColumns` tuple table. A file with parse diagnostics
//!   or an unrecognized shape reports the table as not found.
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

	let mut Problems: Vec<String> = Vec::new();

	for Field in Fields {
		let Some(Values) = Table_Field_Values(&Text, Marker, Field) else {
			Out.Error(Check, &format!("{Path}: table `{Marker}` was not found"));

			return;
		};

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

/// Check static Sky shell pages for duplicate `id` attributes within one file.
fn Check_Shell_IDs(Root: &std::path::Path, Out: &mut Report::Report) {
	let Walk_Options = Walk_Options {
		Extensions: Some(&[".astro"]),

		Ignore_Directories: Hosted::Scan::Policies::Policy::First_Party_Source.Skip_Directories(),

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

/// Values of `Field` across the generated table declaration named by
/// `Marker`, parsed through the shared OXC boundary.
fn Table_Field_Values(Text: &str, Marker: &str, Field: &str) -> Option<Vec<String>> {
	let Name = Marker.rsplit(' ').next()?;

	let Allocator = Syntactic::TypeScript::Oxc::Allocator::default();

	let Parsed = Syntactic::TypeScript::Parse::File::Fn(
		&Allocator,
		Text,
		"generated-table.ts",
	);

	if !Parsed.diagnostics.is_empty() {
		return None;
	}

	let Init = Variable_Init(&Parsed.program, Name)?;

	match Init {
		Expression::ArrayExpression(Array) => {
			Some(Array_Field_Values(Array, Field))
		},

		Expression::CallExpression(Call) => {
			if Field != "Family" {
				return None;
			}

			let Expression::StaticMemberExpression(Member) = &Call.callee
			else {
				return None;
			};

			if Member.property.name.as_str() != "map" {
				return None;
			}

			let Expression::Identifier(Target) = &Member.object else {
				return None;
			};

			let Init = Variable_Init(&Parsed.program, Target.name.as_str())?;

			let Expression::ArrayExpression(Columns) = Init else {
				return None;
			};

			Some(First_Tuple_Column_Values(Columns))
		},

		_ => None,
	}
}

fn Variable_Init<'a, 'b>(
	Program: &'b Program<'a>,

	Name: &str,
) -> Option<&'b Expression<'a>> {
	for Statement in &Program.body {
		let Declaration = match Statement {
			Statement::VariableDeclaration(Declared) => Some(&**Declared),

			Statement::ExportDeclaration(Export) => match &Export.declaration {
				Declaration::VariableDeclaration(Declared) => Some(&**Declared),

				_ => None,
			},

			_ => None,
		};

		let Some(Declaration) = Declaration else {
			continue;
		};

		for Declarator in &Declaration.declarations {
			if let BindingPattern::BindingIdentifier(Ident) = &Declarator.id {
				if Ident.name.as_str() == Name {
					return Declarator.init.as_ref();
				}
			}
		}
	}

	None
}

fn Array_Field_Values(Array: &ArrayExpression<'_>, Field: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Element in &Array.elements {
		let ArrayExpressionElement::ObjectExpression(Object) = Element else {
			continue;
		};

		for Kind in &Object.properties {
			let ObjectPropertyKind::ObjectProperty(Property) = Kind else {
				continue;
			};

			let Matches = match &Property.key {
				PropertyKey::StaticIdentifier(Key) => Key.name.as_str() == Field,

				PropertyKey::StaticStringLiteral(Key) => {
					Key.value.as_str() == Some(Field)
				},

				_ => false,
			};

			if !Matches {
				continue;
			}

			if let Expression::StringLiteral(Lit) = &Property.value {
				if let Some(Value) = Lit.value.as_str() {
					Out.push(Value.to_string());
				}
			}
		}
	}

	Out
}

fn First_Tuple_Column_Values(Columns: &ArrayExpression<'_>) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Element in &Columns.elements {
		let ArrayExpressionElement::ArrayExpression(Tuple) = Element else {
			continue;
		};

		let Some(ArrayExpressionElement::StringLiteral(Lit)) =
			Tuple.elements.first()
		else {
			continue;
		};

		if let Some(Value) = Lit.value.as_str() {
			Out.push(Value.to_string());
		}
	}

	Out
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

	use super::{Attribute_Values, Find_Duplicates, Table_Field_Values};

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
		let Text = "export const Rows: readonly Row[] = [\n\t{ Family: \"alpha\" },\n\t{ Family: \"beta\" }\n];\n";

		assert_eq!(
			Table_Field_Values(Text, "export const Rows", "Family"),
			Some(vec![String::from("alpha"), String::from("beta")])
		);
	}

	#[test]
	fn TableFieldsReadMappedColumnRows() {
		let Text = "const Columns = [[\"alpha\"], [\"beta\"]];\nexport const Rows = Columns.map(([Family]) => ({ Family }));\n";

		assert_eq!(
			Table_Field_Values(Text, "export const Rows", "Family"),
			Some(vec![String::from("alpha"), String::from("beta")])
		);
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
use Syntactic::TypeScript::Oxc::Ast::ast::{
	ArrayExpression,
	ArrayExpressionElement,
	BindingPattern,
	Declaration,
	Expression,
	ObjectPropertyKind,
	Program,
	PropertyKey,
	Statement,
};
use ::ValidateModel::{
	Options,
	Report,
	Repository::{Relative_To, Walk, Walk_Options},
};
