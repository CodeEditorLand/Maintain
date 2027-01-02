//! # CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer::StockCustomers: infer stock MainThread customers from the pinned upstream tree
//!
//! ## Contract
//!
//! - `Fn(LandRoot:&Path, Facts:&Store::Upstream::VSCodeProtocol::Fact,
//!   Upstream:&BBTreeMap<...>) -> Result<BBTreeMap<String,Vec<Struct>>,
//!   String>`: scan the pinned `Constants::StockRoot::Const` `mainThread*.ts`
//!   files for `class` declarations implementing `MainThread*Shape`, index
//!   their `$` methods per declared and inherited shape, and refuse a customer
//!   whose shape has a method it does not implement.
//!
//! ## Limits
//!
//! - One leaf of
//!   `CodegenMainThreadProtocol::MainThreadProtocol::Derive::Infer`; the parent
//!   module owns the shared contract.

/// Infer stock MainThread customers from the pinned upstream tree.
pub fn Fn(
	LandRoot: &Path,

	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Upstream: &BBTreeMap<
		String,
		(String, String, Store::Upstream::VSCodeProtocolMethod::Type),
	>,
) -> Result<BBTreeMap<String, Vec<Struct>>, String> {
	let Directory = LandRoot.join(StockRoot);

	let Entries = std::fs::read_dir(&Directory).map_err(|Why| {
		format!(
			"main-thread protocol: stock customer directory {} not readable: {Why}",
			StockRoot
		)
	})?;

	let mut Files: Vec<std::path::PathBuf> = Vec::new();

	for Entry in Entries {
		let Path = Entry
			.map_err(|Why| {
				format!("main-thread protocol: stock entry error: {Why}")
			})?
			.path();

		let Name =
			Path.file_name().and_then(|Name| Name.to_str()).unwrap_or("");

		if Name.starts_with("mainThread") && Name.ends_with(".ts") {
			Files.push(Path);
		}
	}

	Files.sort();

	let mut ByShape: BBTreeMap<String, Vec<Struct>> = BBTreeMap::new();

	for Path in Files {
		let Text = Hosted::Scan::File::Text(&Path).map_err(|Why| {
			format!(
				"main-thread protocol: stock customer {} not readable: {Why}",
				Path.display()
			)
		})?;

		let Text = Text.as_ref();

		let File = Path
			.file_name()
			.and_then(|Name| Name.to_str())
			.unwrap_or("")
			.to_string();

		let mut Search = 0usize;

		while let Some(Relative) = Text[Search..].find("class ") {
			let Start = Search + Relative + "class ".len();

			let Rest = &Text[Start..];

			let ClassLength = Rest
				.char_indices()
				.take_while(|(_, Character)| {
					Character.is_alphanumeric()
						|| *Character == '_'
						|| *Character == '$'
				})
				.map(|(Index, Character)| Index + Character.len_utf8())
				.last()
				.unwrap_or(0);

			if ClassLength == 0 {
				Search = Start;

				continue;
			}

			let Class = Rest[..ClassLength].to_string();

			let After = Start + ClassLength;

			let Some(BraceRelative) = Text[After..].find('{') else {
				break;
			};

			let Declaration = &Text[After..After + BraceRelative];

			let Brace = After + BraceRelative;

			let Some(End) = MatchBrace(&Text, Brace) else {
				break;
			};

			if let Some(ImplementsPosition) = Declaration.find("implements") {
				let Implements =
					&Declaration[ImplementsPosition + "implements".len()..];

				let mut ShapeTokens: Vec<String> = Vec::new();

				for Part in Implements.split(',') {
					let Trimmed = Part.trim();

					let Token =
						Trimmed.rsplit('.').next().unwrap_or(Trimmed).trim();

					if Token.starts_with("MainThread")
						&& Token.contains("Shape")
						&& Token.chars().all(|Character| {
							Character.is_alphanumeric() || Character == '_'
						}) {
						ShapeTokens.push(Token.to_string());
					}
				}

				if !ShapeTokens.is_empty() {
					let Methods = ExtractClassMethods(&Text[Brace + 1..End]);

					for Shape in ShapeTokens {
						let mut Registered: BBTreeSet<String> =
							BBTreeSet::new();

						Registered.insert(Shape.clone());

						for Base in Facts.Shape_Heritage_Chain(&Shape) {
							Registered.insert(Base);
						}

						for Registered_Shape in Registered {
							ByShape.entry(Registered_Shape).or_default().push(
								Struct {
									File: File.clone(),

									Class: Class.clone(),

									Methods: Methods.clone(),
								},
							);
						}
					}
				}
			}

			Search = End + 1;
		}
	}

	let mut ShapeMethods: BBTreeMap<String, BBTreeSet<String>> =
		BBTreeMap::new();

	for (Shape, Method, _) in Upstream.values() {
		ShapeMethods.entry(Shape.clone()).or_default().insert(Method.clone());
	}

	for (Shape, Methods) in ShapeMethods {
		if let Some(Customers) = ByShape.get(&Shape) {
			let Heritage = Facts.Shape_Heritage_Chain(&Shape);

			for Method in Methods {
				let Direct = Customers
					.iter()
					.any(|Customer| Customer.Methods.contains(&Method));

				let Inherited = Heritage.iter().any(|Base| {
					ByShape.get(Base).is_some_and(|Base_Customers| {
						Base_Customers
							.iter()
							.any(|Customer| Customer.Methods.contains(&Method))
					})
				});

				if !Direct && !Inherited {
					let Found = Customers
						.iter()
						.map(|Customer| {
							format!("{}#{}", Customer.File, Customer.Class)
						})
						.collect::<Vec<String>>()
						.join(", ");

					return Err(format!(
						"main-thread protocol: stock customer for {Shape} found ({Found}) but method {Method} was not found; parser drift or inherited method"
					));
				}
			}
		}
	}

	Ok(ByShape)
}

use std::path::Path;

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use crate::MainThreadProtocol::{
	Constants::StockRoot::Const as StockRoot,
	Derive::Infer::{
		Customer::Struct,
		ExtractClassMethods::Fn as ExtractClassMethods,
		MatchBrace::Fn as MatchBrace,
	},
};
