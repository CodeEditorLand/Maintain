//! # Derive::Define::Extract::Resolve: resolve one define field to its string value
//!
//! ## Contract
//!
//! - `Fn(Expression:&syn::Expr, Items:&[syn::Item], Path:&str, Root:&Path) ->
//!   Result<Option<String>, Vec<String>>`: return the value of a string literal,
//!   resolve an unqualified same-module constant or a `crate::...` constant path
//!   to its string-literal initialiser, and return `None` for any other
//!   expression.
//! - `MUST` resolve named constants through `syn` const items and out-of-line
//!   `crate::` module files under `Root`, never by regex or text substitution.
//! - Refuses a missing module, unreadable module file, missing constant or
//!   non-string constant initialiser with `Err(Vec<String>)` prefixed with
//!   `Path`.
//!
//! ## Limits
//!
//! - Resolves only a string-literal initialiser; macros, concatenations,
//!   inline modules, `use` aliases and re-export paths are not evaluated.
//! - Derives the crate source directory from the `/Source/` segment of `Path`.

/// Resolve one define field to its string value.
pub fn Fn(
	Expression: &syn::Expr,

	Items: &[syn::Item],

	Path: &str,

	Root: &std::path::Path,
) -> Result<Option<String>, Vec<String>> {
	if let Some(Value) = crate::Table::Str::Fn(Expression) {
		return Ok(Some(Value));
	}

	let syn::Expr::Path(Value) = Expression else {
		return Ok(None);
	};

	let Segments: Vec<String> = Value
		.path
		.segments
		.iter()
		.map(|Each| Each.ident.to_string())
		.collect();

	if Segments.is_empty() {
		return Ok(None);
	}

	if Segments.len() == 1 {
		let Some(Initialiser) = Find_Const(Items, &Segments[0]) else {
			return Err(vec![format!(
				"{Path}: named constant `{}` is not declared in the table module",
				Segments[0]
			)]);
		};

		return String_Value(Initialiser, Path, &Segments[0]);
	}

	if Segments.first().map(String::as_str) != Some("crate") {
		return Err(vec![format!(
			"{Path}: named constant path `{}` is not crate-qualified",
			Segments.join("::")
		)]);
	}

	let Source_Directory = Crate_Source(Path, Root)?;

	let Const_Name = Segments[Segments.len() - 1].clone();

	let Module_Segments = &Segments[1..Segments.len() - 1];

	let Resolved_Items =
		Module_Items(Path, &Source_Directory, Module_Segments)?;

	let Some(Initialiser) = Find_Const(&Resolved_Items, &Const_Name) else {
		return Err(vec![format!(
			"{Path}: named constant `{}` has no `{Const_Name}` declaration",
			Segments.join("::")
		)]);
	};

	String_Value(Initialiser, Path, &Segments.join("::"))
}

fn Find_Const<'a>(Items: &'a [syn::Item], Name: &str) -> Option<&'a syn::Expr> {
	for Item in Items {
		if let syn::Item::Const(Value) = Item {
			if Value.ident == Name {
				return Some(Value.expr.as_ref());
			}
		}
	}

	None
}

fn String_Value(
	Initialiser: &syn::Expr,

	Path: &str,

	Name: &str,
) -> Result<Option<String>, Vec<String>> {
	match crate::Table::Str::Fn(Initialiser) {
		Some(Value) => Ok(Some(Value)),

		None => Err(vec![format!(
			"{Path}: named constant `{Name}` is not a string literal"
		)]),
	}
}

fn Crate_Source(
	Path: &str,

	Root: &std::path::Path,
) -> Result<std::path::PathBuf, Vec<String>> {
	let Slash = Path.replace('\\', "/");

	let Some(Offset) = Slash.find("/Source/") else {
		return Err(vec![format!(
			"{Path}: source path has no `/Source/` segment for named constant resolution"
		)]);
	};

	let Prefix = &Slash[..Offset + "/Source/".len()];

	Ok(Root.join(Prefix))
}

fn Module_Items(
	Path: &str,

	Source_Directory: &std::path::Path,

	Segments: &[String],
) -> Result<Vec<syn::Item>, Vec<String>> {
	if Segments.is_empty() {
		let At = Source_Directory.join("Library.rs");

		let Text = std::fs::read_to_string(&At).map_err(|Cause| {
			vec![format!(
				"{Path}: cannot read crate root {} for named constant: {Cause}",
				At.display()
			)]
		})?;

		let Parsed = syn::parse_file(&Text).map_err(|Each| {
			vec![format!("{Path}: cannot parse {}: {Each}", At.display())]
		})?;

		return Ok(Parsed.items);
	}

	let mut Directory = Source_Directory.to_path_buf();

	let mut Items: Vec<syn::Item> = Vec::new();

	for Segment in Segments {
		let Direct = Directory.join(format!("{Segment}.rs"));

		let At = match Direct.is_file() {
			true => Direct,

			false => {
				let Nested = Directory.join(Segment).join("mod.rs");

				if Nested.is_file() {
					Nested
				} else {
					return Err(vec![format!(
						"{Path}: module `{Segment}` is not readable under {} for named constant resolution",
						Directory.display()
					)]);
				}
			},
		};

		let Text = std::fs::read_to_string(&At).map_err(|Cause| {
			vec![format!(
				"{Path}: cannot read module {} for named constant: {Cause}",
				At.display()
			)]
		})?;

		let Parsed = syn::parse_file(&Text).map_err(|Each| {
			vec![format!("{Path}: cannot parse module {}: {Each}", At.display())]
		})?;

		Items = Parsed.items;

		Directory = Directory.join(Segment.as_str());
	}

	Ok(Items)
}
