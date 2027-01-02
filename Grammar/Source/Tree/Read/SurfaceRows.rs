//! # Grammar::Tree::Read::SurfaceRows: the unique surface rows of a surface table
//!
//! ## Contract
//!
//! - `Fn(File:&Path, Family:&str) -> syn::Result<Vec<String>>`: every unique
//!   surface row in a Maintain-generated surface table, filtered to `Family`
//!   when it is non-empty.
//! - Compact tables are decoded from the shared `STRINGS` pool and the
//!   `SURFACE_SURFACE`/`NATIVE_SURFACE` packed `u16` columns emitted by
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Render::Rust::Fn`;
//!   legacy literal `Surface: "..."` rows remain accepted when no compact
//!   pool/columns exist.
//!
//! ## Limits
//!
//! - Refuses malformed compact tables (non-string pool entries, non-integer
//!   column entries, non-literal entries or an index outside the `STRINGS`
//!   pool) as `syn::Error`.
//! - One leaf of `Grammar::Tree::Read`; the parent module owns the shared
//!   contract.

/// Every unique surface row in a Maintain-generated surface table, filtered
/// to `Family` when it is non-empty.
///
/// Compact tables share one `STRINGS` pool and packed `u16` columns for the
/// `SURFACES` and `NATIVE` tables; both columns are decoded and deduplicated so
/// `Implemented`/`Missing` count unique surfaces only. Legacy literal tables
/// (`Surface: "..."`) fall back to the original lexical scan.
pub(crate) fn Fn(
	File: &std::path::Path,

	Family: &str,
) -> syn::Result<Vec<String>> {
	let Text = match std::fs::read_to_string(File) {
		Ok(Each) => Each,

		Err(Why) => {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				format!("cannot read {}: {Why}", File.display()),
			));
		},
	};

	let Descriptor = Text.contains("const STRINGS:")
		&& Text.contains("const MEMBER:")
		&& Text.contains("const FAMILY:");

	let Compact = Text.contains("const STRINGS:")
		&& (Text.contains("const SURFACE_SURFACE:")
			|| Text.contains("const NATIVE_SURFACE:"));

	let mut Rows: Vec<String> = match true {
		_ if Descriptor => Descriptor_Rows(&Text)?,

		_ if Compact => Compact_Rows(&Text)?,

		_ => Literal_Rows(&Text),
	};

	let Prefix = format!("{Family}/");

	Rows.retain(|Row| {
		Family.is_empty() || Row == Family || Row.starts_with(&Prefix)
	});

	Rows.sort();

	Rows.dedup();

	Ok(Rows)
}

/// Decode the canonical SurfaceDescriptor table (`STRINGS` pool +
/// `MEMBER`/`FAMILY` columns).
fn Descriptor_Rows(Text: &str) -> syn::Result<Vec<String>> {
	let File = syn::parse_file(Text)?;

	let mut Strings: Option<Vec<String>> = None;

	let mut Member_Column: Option<Vec<usize>> = None;

	let mut Family_Column: Option<Vec<usize>> = None;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		match Constant.ident.to_string().as_str() {
			"STRINGS" => Strings = Some(String_Array(&Constant.expr)?),

			"MEMBER" => Member_Column = Some(Index_Array(&Constant.expr)?),

			"FAMILY" => Family_Column = Some(Index_Array(&Constant.expr)?),

			_ => {},
		}
	}

	let (Some(Strings), Some(Member_Column), Some(Family_Column)) =
		(Strings, Member_Column, Family_Column)
	else {
		return Err(syn::Error::new(
			proc_macro2::Span::call_site(),
			"Grammar::Tree::Read::SurfaceRows: descriptor table lacks STRINGS/MEMBER/FAMILY columns",
		));
	};

	let mut Rows: Vec<String> = Vec::new();

	for Index in 0..Member_Column.len() {
		let Family = Family_Column
			.get(Index)
			.and_then(|Each| Strings.get(*Each))
			.map(String::as_str)
			.unwrap_or("");

		if Family != "Surface" {
			continue;
		}

		let Some(Member) =
			Member_Column.get(Index).and_then(|Each| Strings.get(*Each))
		else {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				"Grammar::Tree::Read::SurfaceRows: surface row index is outside the `STRINGS` pool",
			));
		};

		Rows.push(Member.split('#').next().unwrap_or(Member).to_string());
	}

	Ok(Rows)
}

/// Decode the compact `STRINGS` pool and surface columns of a generated table.
fn Compact_Rows(Text: &str) -> syn::Result<Vec<String>> {
	let File = syn::parse_file(Text)?;

	let mut Strings: Option<Vec<String>> = None;

	let mut Surface_Column: Option<Vec<usize>> = None;

	let mut Native_Column: Option<Vec<usize>> = None;

	for Item in &File.items {
		let syn::Item::Const(Constant) = Item else {
			continue;
		};

		let Name = Constant.ident.to_string();

		match Name.as_str() {
			"STRINGS" => {
				Strings = Some(String_Array(&Constant.expr)?);
			},

			"SURFACE_SURFACE" => {
				Surface_Column = Some(Index_Array(&Constant.expr)?);
			},

			"NATIVE_SURFACE" => {
				Native_Column = Some(Index_Array(&Constant.expr)?);
			},

			_ => {},
		}
	}

	let Strings = match Strings {
		Some(Each) => Each,

		None => {
			return Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				"Grammar::Tree::Read::SurfaceRows: compact table has no `STRINGS` pool",
			));
		},
	};

	let mut Rows: Vec<String> = Vec::new();

	for Column in [Surface_Column, Native_Column].into_iter().flatten() {
		for Index in Column {
			let Value = match Strings.get(Index) {
				Some(Each) => Each,

				None => {
					return Err(syn::Error::new(
						proc_macro2::Span::call_site(),
						format!(
							"Grammar::Tree::Read::SurfaceRows: surface index {Index} is outside the `STRINGS` pool"
						),
					));
				},
			};

			Rows.push(Value.clone());
		}
	}

	Ok(Rows)
}

/// Decode legacy literal `Surface: "..."` rows.
fn Literal_Rows(Text: &str) -> Vec<String> {
	let mut Rows: Vec<String> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		let Rest = match Trimmed.strip_prefix("Surface:") {
			Some(Each) => Each.trim(),

			None => continue,
		};

		let Rest = match Rest.strip_prefix('"') {
			Some(Each) => Each,

			None => continue,
		};

		let End = match Rest.find('"') {
			Some(Each) => Each,

			None => continue,
		};

		Rows.push(Rest[..End].to_string());
	}

	Rows
}

/// Unwrap `&[...]` or `[...]` into its array expression.
fn Array<'a>(Expression: &'a syn::Expr) -> syn::Result<&'a syn::ExprArray> {
	match Expression {
		syn::Expr::Reference(Value) => Array(&Value.expr),

		syn::Expr::Array(Value) => Ok(Value),

		_ => {
			Err(syn::Error::new(
				proc_macro2::Span::call_site(),
				"Grammar::Tree::Read::SurfaceRows: compact initialiser is not an array",
			))
		},
	}
}

/// Decode one `&[&'static str]` array.
fn String_Array(Expression: &syn::Expr) -> syn::Result<Vec<String>> {
	let Values = Array(Expression)?;

	let mut Out: Vec<String> = Vec::new();

	for Element in &Values.elems {
		match Element {
			syn::Expr::Lit(Literal) => {
				match &Literal.lit {
					syn::Lit::Str(Text) => Out.push(Text.value()),

					_ => {
						return Err(syn::Error::new(
							proc_macro2::Span::call_site(),
							"Grammar::Tree::Read::SurfaceRows: `STRINGS` contains a non-string element",
						));
					},
				}
			},

			_ => {
				return Err(syn::Error::new(
					proc_macro2::Span::call_site(),
					"Grammar::Tree::Read::SurfaceRows: `STRINGS` contains a non-literal element",
				));
			},
		}
	}

	Ok(Out)
}

/// Decode one `&[u16]` index column.
fn Index_Array(Expression: &syn::Expr) -> syn::Result<Vec<usize>> {
	let Values = Array(Expression)?;

	let mut Out: Vec<usize> = Vec::new();

	for Element in &Values.elems {
		match Element {
			syn::Expr::Lit(Literal) => {
				match &Literal.lit {
					syn::Lit::Int(Value) => {
						Out.push(Value.base10_parse::<usize>()?)
					},

					_ => {
						return Err(syn::Error::new(
							proc_macro2::Span::call_site(),
							"Grammar::Tree::Read::SurfaceRows: surface column contains a non-integer element",
						));
					},
				}
			},

			_ => {
				return Err(syn::Error::new(
					proc_macro2::Span::call_site(),
					"Grammar::Tree::Read::SurfaceRows: surface column contains a non-literal element",
				));
			},
		}
	}

	Ok(Out)
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Fixture(Name: &str, Text: &str) -> std::path::PathBuf {
		static NEXT: std::sync::atomic::AtomicUsize =
			std::sync::atomic::AtomicUsize::new(0);

		let Directory = TestSupport::Scratch::Dir::Fn(
			"land-grammar-surface-rows",
			&format!(
				"{Name}-{}",
				NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
			),
		);

		TestSupport::Scratch::Write::Fn(&Directory, "Surfaces.rs", Text)
	}

	fn Clean(Path: &std::path::Path) {
		if let Some(Directory) = Path.parent() {
			TestSupport::Scratch::Clean::Fn(Directory);
		}
	}

	#[test]
	fn Decodes_Compact_Pooled_Surface_Columns_With_Family_Filter() {
		let Path = Fixture(
			"compact",
			"const STRINGS:&[&'static str] = &[\"ExtHostRPC/AlphaShape\", \"Mountain/ExtHostRPC/AlphaShape\", \"VSCodeAPI/window/alpha\", \"Node/fs\", \"ProductTile\"];\nconst SURFACE_SURFACE:&[u16] = &[0, 2, 3];\nconst NATIVE_SURFACE:&[u16] = &[2];\n",
		);

		assert_eq!(
			Fn(&Path, "").expect("compact rows"),
			vec![
				"ExtHostRPC/AlphaShape".to_string(),
				"Node/fs".to_string(),
				"VSCodeAPI/window/alpha".to_string(),
			]
		);

		assert_eq!(
			Fn(&Path, "VSCodeAPI").expect("family rows"),
			vec!["VSCodeAPI/window/alpha".to_string()]
		);

		assert_eq!(
			Fn(&Path, "ExtHostRPC").expect("family rows"),
			vec!["ExtHostRPC/AlphaShape".to_string()]
		);

		Clean(&Path);
	}

	#[test]
	fn Decodes_Legacy_Literal_Rows_And_Deduplicates() {
		let Path = Fixture(
			"legacy",
			"pub const SURFACES:&[Row] = &[\n    Row {\n        Surface: \"VSCodeAPI/window/beta\",\n        Tile: \"t\",\n        Match: \"exact\",\n        Provider: \"Native\",\n        State: \"ProductTile\",\n    },\n    Row {\n        Surface: \"ExtHostRPC/BetaShape\",\n        Tile: \"t\",\n        Match: \"exact\",\n        Provider: \"Passthrough\",\n        State: \"ProductTile\",\n    },\n    Row {\n        Surface: \"VSCodeAPI/window/beta\",\n        Tile: \"t2\",\n        Match: \"exact\",\n        Provider: \"Native\",\n        State: \"ProductTile\",\n    },\n];\n",
		);

		assert_eq!(
			Fn(&Path, "").expect("legacy rows"),
			vec![
				"ExtHostRPC/BetaShape".to_string(),
				"VSCodeAPI/window/beta".to_string(),
			]
		);

		assert_eq!(
			Fn(&Path, "VSCodeAPI").expect("legacy family rows"),
			vec!["VSCodeAPI/window/beta".to_string()]
		);

		Clean(&Path);
	}

	#[test]
	fn Refuses_Compact_Surface_Index_Outside_Strings_Pool() {
		let Path = Fixture(
			"compact-index-error",
			"const STRINGS:&[&'static str] = &[\"ExtHostRPC/AlphaShape\"];\nconst SURFACE_SURFACE:&[u16] = &[0, 5];\n",
		);

		let Error = Fn(&Path, "").expect_err("out of range surface index");

		assert!(
			Error.to_string().contains("outside the `STRINGS` pool"),
			"{Error}"
		);

		Clean(&Path);
	}

	#[test]
	fn Refuses_Compact_Non_String_Pool_Element() {
		let Path = Fixture(
			"compact-pool-error",
			"const STRINGS:&[&'static str] = &[\"ExtHostRPC/AlphaShape\", 7];\nconst SURFACE_SURFACE:&[u16] = &[0];\n",
		);

		let Error = Fn(&Path, "").expect_err("non-string pool element");

		assert!(Error.to_string().contains("non-string element"), "{Error}");

		Clean(&Path);
	}

	#[test]
	fn Refuses_Compact_Non_Integer_Column_Element() {
		let Path = Fixture(
			"compact-column-error",
			"const STRINGS:&[&'static str] = &[\"ExtHostRPC/AlphaShape\"];\nconst SURFACE_SURFACE:&[u16] = &[true];\n",
		);

		let Error = Fn(&Path, "").expect_err("non-integer column element");

		assert!(Error.to_string().contains("non-integer element"), "{Error}");

		Clean(&Path);
	}
}
