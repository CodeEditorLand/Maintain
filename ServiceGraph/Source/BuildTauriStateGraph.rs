//! # ServiceGraph::BuildTauriStateGraph: Mountain's Tauri managed-state graph
//!
//! ## Contract
//!
//! - `Fn(Root, Options) -> Result<Tauri::ServiceGraphTauri, String>`: walk Mountain's
//!   authored `.rs` sources, collect `State<T>` consumers, `.manage(expr)`
//!   providers, `use ... as` aliases, declared type names and `pub` struct
//!   field types, then derive each provider's managed type from the Rust source
//!   itself (`Arc::new(T::...)`, `T::Struct(...)`, `let` bindings in the same
//!   file, field clones such as `Prepared.AppStateArc`, `use ... as` and `pub
//!   type Type = ...`).
//! - Refuses a source file that cannot be read or parsed.
//!
//! ## Limits
//!
//! - Provider inference covers the shapes Mountain uses today; an expression it
//!   cannot classify is `unresolved` and is not counted as managed.

/// Build the Tauri managed-state graph.
///
/// # Errors
///
/// Returns an error when a Mountain source file cannot be read or parsed as
/// Rust.
pub fn Fn(
	Root: &std::path::Path,

	Options: &crate::Options::ServiceGraphOptionsRow,
) -> Result<crate::Tauri::ServiceGraphTauri, String> {

	Hosted::Scan::Cache::Bind(Root);

	let SourceRoot = Root.join(
		Options
			.MountainSource
			.as_deref()
			.unwrap_or(crate::Constants::DefaultMountainSource),
	);

	let Files = crate::WalkFiles::Fn(&SourceRoot, &[".rs"]);

	let mut Consumers: BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	let mut Providers: Vec<crate::Model::TauriProvider> = Vec::new();

	let mut Texts: BBTreeMap<String, String> = BBTreeMap::new();

	let mut AliasesByFile: BBTreeMap<String, BBTreeMap<String, String>> =
		BBTreeMap::new();

	let mut DeclaredTypes: BBTreeSet<String> = BBTreeSet::new();

	let mut FieldTypes: BBTreeMap<String, FieldInfo> = BBTreeMap::new();

	for File in &Files {
		let RelativePath =
			Hosted::Path::Relative::Fn(&SourceRoot, File).unwrap_or_default();

		let Parsed =
			Hosted::Scan::File::Parsed::<Result<Parsed_Source, String>>(
				"servicegraph-tauri-source",

				File,

				|Text| {
					let FileAst = syn::parse_file(Text)
						.map_err(|Why| format!("{RelativePath}: {Why}"))?;

					let Consumers = crate::ParseStateConsumers::Fn(Text);

					let Providers = crate::ParseManageCalls::Fn(Text);

					let Aliases = crate::ParseRustAliases::Fn(Text);

					let Declared_Types = crate::ParseRustTypeNames::Fn(Text);

					let mut Fields: BBTreeMap<String, FieldInfo> =
						BBTreeMap::new();

					let mut Collector = FieldCollector {
						RelativePath: &RelativePath,

						Out: &mut Fields,
					};

					syn::visit::Visit::visit_file(&mut Collector, &FileAst);

					Ok(Parsed_Source {
						Consumers,

						Providers,

						Aliases,

						Declared_Types,

						Fields,

						Text: Text.to_string(),
					})
				},
			)
			.map_err(|Why| format!("{}: {Why}", File.display()))?;

		let Source = match Parsed.as_ref() {
			Ok(Value) => Value.clone(),

			Err(Why) => return Err(Why.clone()),
		};

		for Type in Source.Consumers {
			Consumers.entry(Type).or_default().insert(RelativePath.clone());
		}

		for Expression in Source.Providers {
			Providers.push(crate::Model::TauriProvider {
				file: RelativePath.clone(),

				expression: Expression,

				Type: None,
			});
		}

		AliasesByFile.insert(RelativePath.clone(), Source.Aliases);

		for Name in Source.Declared_Types {
			DeclaredTypes.insert(Name);
		}

		for (Name, Info) in Source.Fields {
			FieldTypes.entry(Name).or_insert(Info);
		}

		Texts.insert(RelativePath, Source.Text);
	}

	let Analysis = TauriAnalysis {
		SourceRoot: &SourceRoot,

		Texts: &Texts,

		AliasesByFile: &AliasesByFile,

		DeclaredTypes: &DeclaredTypes,

		FieldTypes: &FieldTypes,
	};

	let mut ProvidersWithTypes = Vec::new();

	for Provider in Providers {
		let Type =
			Analysis.ResolveProvider(&Provider.file, &Provider.expression);

		ProvidersWithTypes.push(crate::Model::TauriProvider {
			file: Provider.file,

			expression: Provider.expression,

			Type,
		});
	}

	let ManagedTypes: BBTreeSet<String> = ProvidersWithTypes
		.iter()
		.filter_map(|Provider| Provider.Type.clone())
		.collect();

	let MissingProviders = Consumers
		.iter()
		.filter(|(Type, _)| !ManagedTypes.contains(*Type))
		.map(|(Type, Files)| {
			crate::Model::MissingProvider {
				Type: Type.clone(),

				files: Files.iter().cloned().collect(),
			}
		})
		.collect();

	let UnresolvedProviders = ProvidersWithTypes
		.iter()
		.filter(|Provider| Provider.Type.is_none())
		.cloned()
		.collect();

	let ManagedWithoutConsumers = ManagedTypes
		.iter()
		.filter(|Type| !Consumers.contains_key(*Type))
		.cloned()
		.collect();

	Ok(crate::Tauri::ServiceGraphTauri {
		Consumers,

		Providers: ProvidersWithTypes,

		MissingProviders,

		UnresolvedProviders,

		ManagedWithoutConsumers,
	})
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct FieldInfo {

	file: String,

	type_: String,
}

/// Everything extracted from one Mountain Rust source in a single parse,
/// persisted across runs by `Hosted::Scan::File::Parsed` keyed by file stamp.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
struct Parsed_Source {

	Consumers: Vec<String>,

	Providers: Vec<String>,

	Aliases: BBTreeMap<String, String>,

	Declared_Types: BBTreeSet<String>,

	Fields: BBTreeMap<String, FieldInfo>,

	Text: String,
}

struct FieldCollector<'a> {

	RelativePath: &'a str,

	Out: &'a mut BBTreeMap<String, FieldInfo>,
}

impl<'ast, 'a> syn::visit::Visit<'ast> for FieldCollector<'a> {

	fn visit_field(&mut self, Node: &'ast syn::Field) {
		if matches!(Node.vis, syn::Visibility::Public(_)) {
			if let Some(Ident) = &Node.ident {
				if !self.Out.contains_key(&Ident.to_string()) {
					if let syn::Type::Path(Path) = &Node.ty {
						if Path.qself.is_none() {
							let Type = Path
								.path
								.segments
								.iter()
								.map(|Each| Each.ident.to_string())
								.collect::<Vec<_>>()
								.join("::");

							if !Type.is_empty() {
								self.Out.insert(
									Ident.to_string(),

									FieldInfo {
										file: self.RelativePath.to_string(),

										type_: Type,
									},
								);
							}
						}
					}
				}
			}
		}

		syn::visit::visit_field(self, Node);
	}
}

struct TauriAnalysis<'a> {

	SourceRoot: &'a std::path::Path,

	Texts: &'a BBTreeMap<String, String>,

	AliasesByFile: &'a BBTreeMap<String, BBTreeMap<String, String>>,

	DeclaredTypes: &'a BBTreeSet<String>,

	FieldTypes: &'a BBTreeMap<String, FieldInfo>,
}

impl<'a> TauriAnalysis<'a> {

	fn ResolveCratePath(&self, Path: &str) -> Option<String> {
		let Rest = Path.strip_prefix("crate::")?;

		let Segments: Vec<&str> =
			Rest.split("::").filter(|Each| !Each.is_empty()).collect();

		let TypeName = *Segments.last()?;

		let DirSegments = &Segments[..Segments.len() - 1];

		let At = self.SourceRoot.join(format!("{}.rs", DirSegments.join("/")));

		if !At.is_file() {
			return None;
		}

		let Relative = Hosted::Path::Relative::Fn(self.SourceRoot, &At)?;

		let Text = match self.Texts.get(&Relative) {
			Some(Text) => Text.clone(),

			None => {
				Hosted::Scan::File::Text(&At)
					.ok()
					.map(|Text| Text.to_string())?
			},
		};

		let File = syn::parse_file(&Text).ok()?;

		let Source = crate::RustSource::ServiceGraphRustSource::New(&Text);

		if TypeName == "Type" {
			for Item in File.items {
				if let syn::Item::Type(Item) = Item {
					if Item.ident == "Type" {
						let Ty = Source.Collapse(Item.ty.span());

						if !Ty.is_empty() {
							return Some(Ty);
						}
					}
				}
			}
		} else if TypeName == "Struct" {
			for Item in File.items {
				if let syn::Item::Struct(Item) = Item {
					if Item.ident == "Struct"
						&& matches!(Item.vis, syn::Visibility::Public(_))

					{
						return DirSegments.last().map(|Each| Each.to_string());
					}
				}
			}
		}

		None
	}

	fn ResolveTypeIn(&self, RelativePath: &str, Token: &str) -> String {
		let Clean = Token.trim();

		if matches!(Clean.strip_prefix("Arc").map(|Rest| Rest.trim_start()), Some(Rest) if Rest.starts_with('<'))

		{
			return Clean.split_whitespace().collect::<Vec<_>>().join(" ");
		}

		if let Some(Aliases) = self.AliasesByFile.get(RelativePath) {
			if let Some(Target) = Aliases.get(Clean) {
				if let Some(Followed) = self.ResolveCratePath(Target) {
					return Followed;
				}

				let Parts: Vec<&str> = Target
					.split("::")
					.filter(|Each| !Each.is_empty())
					.collect();

				let Last = Parts.last().copied().unwrap_or("");

				if (Last == "Struct" || Last == "Type") && Parts.len() > 1 {
					return Parts[Parts.len() - 2].to_string();
				}

				return Last.to_string();
			}
		}

		if Clean.contains("::") {
			return self.ResolveCratePath(Clean).unwrap_or_else(|| {
				Clean.split("::").last().unwrap_or(Clean).to_string()
			});
		}

		Clean.to_string()
	}

	fn ResolveLet(&self, RelativePath: &str, Variable: &str) -> Option<String> {
		let Text = self.Texts.get(RelativePath)?.clone();

		let File = syn::parse_file(&Text).ok()?;

		let mut Finder = LetFinder {
			Source: crate::RustSource::ServiceGraphRustSource::New(&Text),

			Variable: Variable.to_string(),

			Found: None,
		};

		syn::visit::Visit::visit_file(&mut Finder, &File);

		let (Annotation, Init) = Finder.Found?;

		if let Some(Annotation) = Annotation {
			return Some(self.ResolveTypeIn(RelativePath, &Annotation));
		}

		if let syn::Expr::Call(Call) =
			&syn::parse_str::<syn::Expr>(&Init?).ok()?
		{
			if let syn::Expr::Path(Callee) = &*Call.func {
				let Segments: Vec<String> = Callee
					.path
					.segments
					.iter()
					.map(|Each| Each.ident.to_string())
					.collect();

				if Segments.len() == 2
					&& Segments[0] == "Arc"
					&& Segments[1] == "new"
				{
					if let Some(First) = Call.args.first() {
						if let Some(Name) = FirstTypeIdent(First) {
							return Some(format!(
								"Arc<{}>",

								self.ResolveTypeIn(RelativePath, &Name)
							));
						}
					}
				}

				let Last = Segments.last().map(|Each| Each.as_str());

				if Segments
					.first()
					.and_then(|Each| Each.chars().next())
					.map(|Character| Character.is_ascii_uppercase())
					.unwrap_or(false)

					&& Segments.len() >= 2
					&& (Last == Some("new") || Last == Some("Struct"))

				{
					return Some(
						self.ResolveTypeIn(RelativePath, &Segments[0]),
					);
				}
			}
		}

		None
	}

	fn ResolveProvider(
		&self,

		RelativePath: &str,

		ExpressionText: &str,
	) -> Option<String> {
		if ExpressionText.starts_with("crate::") {
			return None;
		}

		match &syn::parse_str::<syn::Expr>(ExpressionText).ok()? {
			syn::Expr::Call(Call) => {
				if let syn::Expr::Path(Callee) = &*Call.func {
					let Segments: Vec<String> = Callee
						.path
						.segments
						.iter()
						.map(|Each| Each.ident.to_string())
						.collect();

					if Segments.len() == 2
						&& Segments[0] == "Arc"
						&& Segments[1] == "new"
					{
						if let Some(First) = Call.args.first() {
							if let Some(Name) = FirstTypeIdent(First) {
								return Some(format!(
									"Arc<{}>",

									self.ResolveTypeIn(RelativePath, &Name)
								));
							}
						}
					}

					let Last = Segments.last().map(|Each| Each.as_str());

					if Segments
						.first()
						.and_then(|Each| Each.chars().next())
						.map(|Character| Character.is_ascii_uppercase())
						.unwrap_or(false)

						&& Segments.len() >= 2
						&& (Last == Some("Struct") || Last == Some("new"))

					{
						return Some(
							self.ResolveTypeIn(RelativePath, &Segments[0]),
						);
					}

					if let Some(First) = Segments.first() {
						if First
							.chars()
							.next()
							.map(|Character| Character.is_ascii_uppercase())
							.unwrap_or(false)

						{
							return Some(First.clone());
						}
					}
				}
			},

			syn::Expr::MethodCall(Method)

				if Method.method == "clone" && Method.args.is_empty() =>
			{
				match &*Method.receiver {
					syn::Expr::Field(Member) => {
						if let syn::Member::Named(Field) = &Member.member {
							if let Some(Info) =
								self.FieldTypes.get(&Field.to_string())

							{
								return Some(
									self.ResolveTypeIn(&Info.file, &Info.type_),
								);
							}

							return None;
						}
					},

					syn::Expr::Path(Path) => {
						if let Some(Ident) = Path.path.get_ident() {
							return self
								.ResolveLet(RelativePath, &Ident.to_string());
						}
					},

					_ => {},
				}
			},

			syn::Expr::Path(Path) => {
				if let Some(Ident) = Path.path.get_ident() {
					return self.ResolveLet(RelativePath, &Ident.to_string());
				}

				if let Some(First) = Path.path.segments.first() {
					let First = First.ident.to_string();

					if First
						.chars()
						.next()
						.map(|Character| Character.is_ascii_uppercase())
						.unwrap_or(false)

					{
						return Some(First);
					}
				}
			},

			_ => {},
		}

		let Bytes = ExpressionText.as_bytes();

		let mut Index = 0usize;

		while Index < Bytes.len() {
			let Byte = Bytes[Index];

			if Byte.is_ascii_alphabetic() || Byte == b'_' {
				let Start = Index;

				Index += 1;

				while Index < Bytes.len()

					&& (Bytes[Index].is_ascii_alphanumeric()
						|| Bytes[Index] == b'_')

				{
					Index += 1;
				}

				let Word = &ExpressionText[Start..Index];

				if Word
					.chars()
					.next()
					.map(|Character| Character.is_ascii_uppercase())
					.unwrap_or(false)

					&& self.DeclaredTypes.contains(Word)

				{
					return Some(Word.to_string());
				}
			} else {
				Index += 1;
			}
		}

		None
	}
}

struct LetFinder<'a> {

	Source: crate::RustSource::ServiceGraphRustSource<'a>,

	Variable: String,

	Found: Option<(Option<String>, Option<String>)>,
}

impl<'ast, 'a> syn::visit::Visit<'ast> for LetFinder<'a> {

	fn visit_local(&mut self, Node: &'ast syn::Local) {
		if self.Found.is_none() {
			let (Pattern, Annotation) = match &Node.pat {
				syn::Pat::Type(Typed) => {
					(&*Typed.pat, Some(self.Source.Collapse(Typed.ty.span())))
				},

				Other => (Other, None),
			};

			if let syn::Pat::Ident(Ident) = Pattern {
				if Ident.ident == self.Variable.as_str() {
					let Init = Node
						.init
						.as_ref()
						.map(|Each| self.Source.Collapse(Each.expr.span()));

					self.Found = Some((Annotation, Init));
				}
			}
		}

		syn::visit::visit_local(self, Node);
	}
}

fn FirstTypeIdent(Expression: &syn::Expr) -> Option<String> {

	match Expression {
		syn::Expr::Call(Call) => {
			if let syn::Expr::Path(Callee) = &*Call.func {
				if Callee.path.segments.len() >= 2 {
					let First = Callee.path.segments.first()?.ident.to_string();

					let Upper = First
						.chars()
						.next()
						.map(|Character| Character.is_ascii_uppercase())
						.unwrap_or(false);

					if Upper {
						return Some(First);
					}
				}
			}

			None
		},

		syn::Expr::Struct(Struct) => {
			let First = Struct.path.segments.first()?.ident.to_string();

			let Upper = First
				.chars()
				.next()
				.map(|Character| Character.is_ascii_uppercase())
				.unwrap_or(false);

			match Upper {
				true => Some(First),

				false => None,
			}
		},

		_ => None,
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use syn::spanned::Spanned;
