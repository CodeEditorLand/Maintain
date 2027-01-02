//! # Derivation::SourceInventory::Rust::Facts: typed Rust facts (signatures, routes, IPC wires, schemas, cfg features)
//!
//! ## Contract
//!
//! - `Collect(File, Path, Crate, Module_Path, Origin, Source)` walks the syn
//!   file (inline modules included) and emits typed `FactRow` rows:
//!   `FunctionSignature` for every function signature (token text of `fn
//!   name(args) -> ret`), `TypeSignature` for every struct/enum/union/trait/
//!   trait-alias/type-alias item (attributes stripped token text),
//!   `FeatureGate` for every `#[cfg(feature = "...")]` / `#[cfg_attr(...)]`
//!   gate on a named item or file inner attribute (`GatedBy:<feature>`, `Flag`
//!   negated for `not(...)`), `Route` for each `Descriptor` row of a
//!   `const Const: [Descriptor; N]` table (Shell/Workbench/ExtensionHost/
//!   Transport/Policy/Status/Title facts), `IpcChannel`/`IpcEvent` for each
//!   `Variant => "wire"` row of a `DefineChannels!`/`DefineSkyEvents!`
//!   invocation and `Schema` (with ordered `Column.<n>` facts) for the rows of
//!   the `Define_Derived_Kind_Table!` macro definition.
//! - Fact owners, attributes, line and digest are deterministic; facts never
//!   invent rows for malformed tables, they are skipped.
//!
//! ## Limits
//!
//! - Fact extraction only; the base item/module/declaration/test rows and
//!   macro contract checks stay in `Derivation::SourceInventory::Rust`.

/// Collect every typed Rust fact of one parsed file.
pub fn Collect(
	File: &syn::File,

	Path: &str,

	Crate: &str,

	Module_Path: &str,

	Origin: DeclarationOrigin::Enum,

	Source: &str,
) -> Vec<FactRow::Struct> {
	let mut Out: Vec<FactRow::Struct> = Vec::new();

	let File_Digest = Paths::Line_Span_Digest(Source, 1, 1);

	for Attr in &File.attrs {
		let Text = quote::quote!(#Attr).to_string();

		for Feature in Feature_Names(&Text) {
			Out.push(FactRow::Struct {
				Family: FactFamily::Enum::FeatureGate,
				Owner: format!("{Path}#file"),
				Attribute: format!("GatedBy:{Feature}"),
				Value: Feature,
				Path: Path.to_string(),
				Crate: Crate.to_string(),
				Module: Module_Path.to_string(),
				Origin,
				Language: Language::Enum::Rust,
				Line: 1,
				Digest: File_Digest.clone(),
				Flag: Negated(&Text),
			});
		}
	}

	Collect_Items(&mut Out, &File.items, Path, Crate, Module_Path, Origin, Source);

	Out
}

fn Collect_Items(
	Out: &mut Vec<FactRow::Struct>,
	Items: &[syn::Item],
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Source: &str,
) {
	for Item in Items {
		let (Start, End) = super::Span_Lines(Item.span());

		let Digest = Paths::Line_Span_Digest(Source, Start, End);

		let Owner = Owner_Of(Item, Crate, Module);

		if let Some(Owner) = &Owner {
			for Attr in Item_Attrs(Item) {
				let Text = quote::quote!(#Attr).to_string();

				for Feature in Feature_Names(&Text) {
					Out.push(FactRow::Struct {
						Family: FactFamily::Enum::FeatureGate,
						Owner: Owner.clone(),
						Attribute: format!("GatedBy:{Feature}"),
						Value: Feature,
						Path: Path.to_string(),
						Crate: Crate.to_string(),
						Module: Module.to_string(),
						Origin,
						Language: Language::Enum::Rust,
						Line: Start,
						Digest: Digest.clone(),
						Flag: Negated(&Text),
					});
				}
			}
		}

		match Item {
			syn::Item::Fn(Declared) => {
				if let Some(Owner) = &Owner {
					let Signature = &Declared.sig;

					Out.push(Simple_Fact(
						FactFamily::Enum::FunctionSignature,
						Owner.as_str(),
						"Signature",
						quote::quote!(#Signature).to_string(),
						Path,
						Crate,
						Module,
						Origin,
						Start,
						&Digest,
					));
				}
			},

			syn::Item::Struct(Declared) => {
				if let Some(Owner) = &Owner {
					Out.push(Type_Signature_Fact(
						Owner, Declared, Path, Crate, Module, Origin, Start, &Digest,
					));
				}
			},

			syn::Item::Union(Declared) => {
				if let Some(Owner) = &Owner {
					Out.push(Type_Signature_Fact(
						Owner, Declared, Path, Crate, Module, Origin, Start, &Digest,
					));
				}
			},

			syn::Item::Enum(Declared) => {
				if let Some(Owner) = &Owner {
					Out.push(Type_Signature_Fact(
						Owner, Declared, Path, Crate, Module, Origin, Start, &Digest,
					));
				}
			},

			syn::Item::Trait(Declared) => {
				if let Some(Owner) = &Owner {
					Out.push(Type_Signature_Fact(
						Owner, Declared, Path, Crate, Module, Origin, Start, &Digest,
					));
				}
			},

			syn::Item::TraitAlias(Declared) => {
				if let Some(Owner) = &Owner {
					Out.push(Type_Signature_Fact(
						Owner, Declared, Path, Crate, Module, Origin, Start, &Digest,
					));
				}
			},

			syn::Item::Type(Declared) => {
				if let Some(Owner) = &Owner {
					Out.push(Type_Signature_Fact(
						Owner, Declared, Path, Crate, Module, Origin, Start, &Digest,
					));
				}
			},

			syn::Item::Const(Declared) => {
				Out.extend(Route_Facts(
					&Declared.ty,
					&Declared.expr,
					Path,
					Crate,
					Module,
					Origin,
					Start,
					&Digest,
				));
			},

			syn::Item::Mod(Declared) => {
				if let Some((_, Inner)) = &Declared.content {
					let Name = Declared.ident.to_string();

					let Next = Paths::Join_Segment(Module, &Name);

					Collect_Items(
						Out,
						Inner,
						Path,
						Crate,
						&Next,
						Origin,
						Source,
					);
				}
			},

			syn::Item::Macro(Declared) => {
				if let Some(Ident) = &Declared.ident {
					if Ident.to_string() == "Define_Derived_Kind_Table" {
						Out.extend(Schema_Facts(
							&Declared.mac.tokens,
							Path,
							Crate,
							Module,
							Origin,
							Start,
							&Digest,
						));
					}
				} else {
					let Name = Declared
						.mac
						.path
						.segments
						.last()
						.map(|Each| Each.ident.to_string())
						.unwrap_or_default();

					let Family = match Name.as_str() {
						"DefineChannels" => Some(FactFamily::Enum::IpcChannel),

						"DefineSkyEvents" => Some(FactFamily::Enum::IpcEvent),

						_ => None,
					};

					if let Some(Family) = Family {
						Out.extend(Wire_Facts(
							Family,
							&Declared.mac.tokens,
							Path,
							Crate,
							Module,
							Origin,
							Start,
							&Digest,
						));
					}
				}
			},

			_ => {},
		}
	}
}

fn Owner_Of(Item: &syn::Item, Crate: &str, Module: &str) -> Option<String> {
	let Name = match Item {
		syn::Item::Fn(Each) => Each.sig.ident.to_string(),

		syn::Item::Struct(Each) => Each.ident.to_string(),

		syn::Item::Union(Each) => Each.ident.to_string(),

		syn::Item::Enum(Each) => Each.ident.to_string(),

		syn::Item::Trait(Each) => Each.ident.to_string(),

		syn::Item::TraitAlias(Each) => Each.ident.to_string(),

		syn::Item::Type(Each) => Each.ident.to_string(),

		syn::Item::Const(Each) => Each.ident.to_string(),

		syn::Item::Static(Each) => Each.ident.to_string(),

		syn::Item::Mod(Each) => Each.ident.to_string(),

		_ => return None,
	};

	Some(Paths::TypeID(Crate, Module, &Name))
}

fn Item_Attrs(Item: &syn::Item) -> &[syn::Attribute] {
	match Item {
		syn::Item::Fn(Each) => &Each.attrs,

		syn::Item::Struct(Each) => &Each.attrs,

		syn::Item::Union(Each) => &Each.attrs,

		syn::Item::Enum(Each) => &Each.attrs,

		syn::Item::Trait(Each) => &Each.attrs,

		syn::Item::TraitAlias(Each) => &Each.attrs,

		syn::Item::Type(Each) => &Each.attrs,

		syn::Item::Const(Each) => &Each.attrs,

		syn::Item::Static(Each) => &Each.attrs,

		syn::Item::Mod(Each) => &Each.attrs,

		_ => &[],
	}
}

fn Simple_Fact(
	Family: FactFamily::Enum,
	Owner: &str,
	Attribute: &str,
	Value: String,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Line: u64,
	Digest: &str,
) -> FactRow::Struct {
	FactRow::Struct {
		Family,
		Owner: Owner.to_string(),
		Attribute: Attribute.to_string(),
		Value,
		Path: Path.to_string(),
		Crate: Crate.to_string(),
		Module: Module.to_string(),
		Origin,
		Language: Language::Enum::Rust,
		Line,
		Digest: Digest.to_string(),
		Flag: false,
	}
}

fn Type_Signature_Fact<T: quote::ToTokens>(
	Owner: &str,
	Declared: &T,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Line: u64,
	Digest: &str,
) -> FactRow::Struct {
	Simple_Fact(
		FactFamily::Enum::TypeSignature,
		Owner,
		"Signature",
		quote::quote!(#Declared).to_string(),
		Path,
		Crate,
		Module,
		Origin,
		Line,
		Digest,
	)
}

fn Feature_Names(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Index = 0usize;

	while let Some(Position) = Text[Index..].find("feature") {
		let mut At = Index + Position + "feature".len();

		let Bytes = Text.as_bytes();

		while At < Bytes.len() && (Bytes[At] as char).is_whitespace() {
			At += 1;
		}

		if At < Bytes.len() && Bytes[At] == b'=' {
			At += 1;

			while At < Bytes.len() && (Bytes[At] as char).is_whitespace() {
				At += 1;
			}

			if At < Bytes.len() && Bytes[At] == b'"' {
				let Start = At + 1;

				if let Some(End) = Text[Start..].find('"') {
					let Name = Text[Start..Start + End].to_string();

					if !Name.is_empty() && !Out.contains(&Name) {
						Out.push(Name);
					}

					Index = Start + End + 1;

					continue;
				}
			}
		}

		Index = At.max(Index + 1);
	}

	Out
}

fn Negated(Text: &str) -> bool {
	Text.contains("not (") || Text.contains("not(")
}

fn Route_Facts(
	Ty: &syn::Type,
	Expr: &syn::Expr,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Line: u64,
	Digest: &str,
) -> Vec<FactRow::Struct> {
	let mut Out: Vec<FactRow::Struct> = Vec::new();

	let syn::Type::Array(Array) = Ty else {
		return Out;
	};

	let syn::Type::Path(Type_Path) = Array.elem.as_ref() else {
		return Out;
	};

	let Is_Descriptor = Type_Path
		.path
		.segments
		.last()
		.map(|Each| Each.ident.to_string() == "Descriptor")
		.unwrap_or(false);

	if !Is_Descriptor {
		return Out;
	}

	let syn::Expr::Array(Items) = Expr else {
		return Out;
	};

	for Each in &Items.elems {
		let syn::Expr::Struct(Literal) = Each else {
			continue;
		};

		let mut ID: Option<String> = None;

		let mut Pairs: Vec<(String, String)> = Vec::new();

		for Field in &Literal.fields {
			let syn::Member::Named(Member) = &Field.member else {
				continue;
			};

			let Value = match &Field.expr {
				syn::Expr::Lit(Literal) => match &Literal.lit {
					syn::Lit::Str(Text) => Some(Text.value()),

					_ => None,
				},

				syn::Expr::Path(Path) => Path
					.path
					.segments
					.last()
					.map(|Each| Each.ident.to_string()),

				_ => None,
			};

			let Some(Value) = Value else {
				continue;
			};

			let Name = Member.to_string();

			if Name == "ID" {
				ID = Some(Value.clone());
			}

			Pairs.push((Name, Value));
		}

		let Some(ID) = ID else {
			continue;
		};

		let Owner = format!("Route/{ID}");

		for Key in [
			"Shell",
			"Workbench",
			"ExtensionHost",
			"Transport",
			"Policy",
			"Status",
			"Title",
		] {
			let Some(Value) = Pairs
				.iter()
				.find(|(Name, _)| Name == Key)
				.map(|(_, Value)| Value.clone())
			else {
				continue;
			};

			Out.push(Simple_Fact(
				FactFamily::Enum::Route,
				Owner.as_str(),
				Key,
				Value,
				Path,
				Crate,
				Module,
				Origin,
				Line,
				Digest,
			));
		}
	}

	Out
}

fn Wire_Facts(
	Family: FactFamily::Enum,
	Tokens: &proc_macro2::TokenStream,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Line: u64,
	Digest: &str,
) -> Vec<FactRow::Struct> {
	let mut Out: Vec<FactRow::Struct> = Vec::new();

	let Trees: Vec<proc_macro2::TokenTree> = Tokens.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index + 3 < Trees.len() {
		if let proc_macro2::TokenTree::Ident(Variant) = &Trees[Index] {
			let Arrow = matches!(&Trees[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '=')
				&& matches!(&Trees[Index + 2], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '>');

			if Arrow {
				if let proc_macro2::TokenTree::Literal(Literal) = &Trees[Index + 3] {
					if let Ok(Text) = syn::parse_str::<syn::LitStr>(&Literal.to_string()) {
						let Owner = format!("{}/{}", Family.As_Str(), Variant);

						Out.push(Simple_Fact(
							Family,
							Owner.as_str(),
							"Wire",
							Text.value(),
							Path,
							Crate,
							Module,
							Origin,
							Line,
							Digest,
						));

						Index += 4;

						continue;
					}
				}
			}
		}

		Index += 1;
	}

	Out
}

fn Schema_Facts(
	Tokens: &proc_macro2::TokenStream,
	Path: &str,
	Crate: &str,
	Module: &str,
	Origin: DeclarationOrigin::Enum,
	Line: u64,
	Digest: &str,
) -> Vec<FactRow::Struct> {
	let mut Out: Vec<FactRow::Struct> = Vec::new();

	let Some(Rows) = Rows_Group(Tokens) else {
		return Out;
	};

	let Trees: Vec<proc_macro2::TokenTree> = Rows.into_iter().collect();

	let mut Index = 0usize;

	while Index + 1 < Trees.len() {
		let Pair = match (&Trees[Index], &Trees[Index + 1]) {
			(proc_macro2::TokenTree::Ident(Variant), proc_macro2::TokenTree::Group(Group))
				if Group.delimiter() == proc_macro2::Delimiter::Brace =>
			{
				Some((Variant.to_string(), Group.stream()))
			},

			_ => None,
		};

		let Some((Variant, Stream)) = Pair else {
			Index += 1;

			continue;
		};

		let mut Doc = String::new();

		let mut Name = String::new();

		let mut Table = String::new();

		let mut Producer = String::new();

		let mut Version: u64 = 0;

		let mut Tag: u64 = 0;

		let mut Slots = String::new();

		let mut Columns: Vec<(String, String)> = Vec::new();

		let Fields: Vec<proc_macro2::TokenTree> = Stream.into_iter().collect();

		let mut At = 0usize;

		while At + 2 < Fields.len() {
			let Key = match &Fields[At] {
				proc_macro2::TokenTree::Ident(Each) => Each.to_string(),

				_ => {
					At += 1;

					continue;
				},
			};

			let Colon = matches!(&Fields[At + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');

			if !Colon {
				At += 1;

				continue;
			}

			match &Fields[At + 2] {
				proc_macro2::TokenTree::Literal(Literal) => {
					match Key.as_str() {
						"Doc" | "Name" | "Table" | "Producer" => {
							if let Ok(Text) = syn::parse_str::<syn::LitStr>(&Literal.to_string()) {
								let Value = Text.value();

								match Key.as_str() {
									"Doc" => Doc = Value,

									"Name" => Name = Value,

									"Table" => Table = Value,

									_ => Producer = Value,
								}
							}
						},

						"Version" => {
							Version = Literal.to_string().parse::<u64>().unwrap_or(0);
						},

						"Tag" => {
							Tag = Literal.to_string().parse::<u64>().unwrap_or(0);
						},

						_ => {},
					}

					At += 3;
				},

				proc_macro2::TokenTree::Ident(Value) => {
					if Key == "Slots" {
						Slots = Value.to_string();
					}

					At += 3;
				},

				proc_macro2::TokenTree::Group(Group) => {
					if Key == "Columns"
						&& Group.delimiter() == proc_macro2::Delimiter::Bracket
					{
						let Inner: Vec<proc_macro2::TokenTree> =
							Group.stream().into_iter().collect();

						let mut Cursor = 0usize;

						while Cursor + 1 < Inner.len() {
							let Entry = match (&Inner[Cursor], &Inner[Cursor + 1]) {
								(
									proc_macro2::TokenTree::Ident(Shape),
									proc_macro2::TokenTree::Group(Paren),
								) if Paren.delimiter()
									== proc_macro2::Delimiter::Parenthesis =>
								{
									let Args: Vec<proc_macro2::TokenTree> =
										Paren.stream().into_iter().collect();

									match Args.first() {
										Some(proc_macro2::TokenTree::Literal(Name_Lit)) => {
											syn::parse_str::<syn::LitStr>(&Name_Lit.to_string())
												.ok()
												.map(|Text| (Shape.to_string(), Text.value()))
										},

										_ => None,
									}
								},

								_ => None,
							};

							if let Some(Entry) = Entry {
								Columns.push(Entry);

								Cursor += 2;

								continue;
							}

							Cursor += 1;
						}
					}

					At += 3;
				},

				_ => {
					At += 1;
				},
			}
		}

		let Schema_Name = match Name.is_empty() {
			true => Variant.clone(),

			false => Name,
		};

		let Owner = format!("Schema/{Schema_Name}");

		let mut Push = |Attribute: &str, Value: String| {
			Out.push(Simple_Fact(
				FactFamily::Enum::Schema,
				Owner.as_str(),
				Attribute,
				Value,
				Path,
				Crate,
				Module,
				Origin,
				Line,
				Digest,
			));
		};

		Push("Variant", Variant);

		if !Doc.is_empty() {
			Push("Doc", Doc);
		}

		if !Table.is_empty() {
			Push("Table", Table);
		}

		if !Producer.is_empty() {
			Push("Producer", Producer);
		}

		Push("Version", Version.to_string());

		Push("Tag", Tag.to_string());

		if !Slots.is_empty() {
			Push("Slots", Slots);
		}

		for (Position, (Shape, Column)) in Columns.into_iter().enumerate() {
			Push(
				&format!("Column.{Position:03}"),
				format!("{Shape}:{Column}"),
			);
		}

		Index += 2;
	}

	Out
}

fn Rows_Group(
	Tokens: &proc_macro2::TokenStream,
) -> Option<proc_macro2::TokenStream> {
	let Trees: Vec<proc_macro2::TokenTree> = Tokens.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index < Trees.len() {
		if let proc_macro2::TokenTree::Group(Group) = &Trees[Index] {
			let Inner: Vec<proc_macro2::TokenTree> = Group.stream().into_iter().collect();

			if Inner.len() >= 2 {
				if let (
					proc_macro2::TokenTree::Ident(_),
					proc_macro2::TokenTree::Group(Row_Group),
				) = (&Inner[0], &Inner[1])
				{
					if Row_Group.delimiter() == proc_macro2::Delimiter::Brace
						&& Group.delimiter() == proc_macro2::Delimiter::Brace
					{
						return Some(Group.stream());
					}
				}
			}

			if Group.delimiter() == proc_macro2::Delimiter::Brace {
				if let Some(Found) = Rows_Group(&Group.stream()) {
					return Some(Found);
				}
			}
		}

		Index += 1;
	}

	None
}

use syn::spanned::Spanned;

use Common::Ontology::Migration::Entry::DeclarationOrigin;
use Common::Ontology::Migration::Inventory::{FactFamily, FactRow, Language};

use super::super::Paths;
