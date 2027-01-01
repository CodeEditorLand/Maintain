//! # DeriveDTO::DTO::Parse::Parse_File: Parse one Rust source file into the current family item list.
//!
//! ## Contract
//!
//! - `Fn`: Parse one Rust source file into the current family item list.
//!
//! ## Limits
//!
//! - One leaf of `DeriveDTO::DTO::Parse`; the parent module owns the shared
//!   contract.

/// Parse one Rust source file into the current family item list.
///
/// # Errors
///
/// Returns the read or `syn` parse refusal naming `File`; a silently skipped
/// source would drop DTO fields from the generated projection.
pub fn Fn(
	Family: &str,

	File: &Path,

	Dir: &Path,

	Module: &[String],

	Items: &mut Vec<Raw_Item>,

	Imports: &mut BBTreeMap<String, BBTreeMap<String, Vec<String>>>,

	Depth: usize,
) -> Result<(), String> {
	if Depth > 24 {
		return Err(format!(
			"dto: {}: module nesting exceeds 24 levels",
			File.display()
		));
	}

	let Text = Hosted::Scan::File::Text(File)
		.map_err(|Why| format!("dto: {}: {Why}", File.display()))?;

	let Parsed = syn::parse_file(&Text)
		.map_err(|Why| format!("dto: {}: {Why}", File.display()))?;

	for Item in &Parsed.items {
		match Item {
			Item::Use(Use) => {
				let Module_Imports =
					Imports.entry(Module.join("::")).or_default();

				Flatten_Use_Tree(&Use.tree, &[], Module, Module_Imports);
			},

			_ => {},
		}
	}

	for Item in &Parsed.items {
		match Item {
			Item::Struct(Struct) => {
				if Is_Test(&Struct.attrs) {
					continue;
				}

				let Serde = Parse_Serde(&Struct.attrs);

				let Name = Struct.ident.to_string();

				let mut Key = Module.to_vec();

				Key.push(Name.clone());

				let mut Fields: Vec<Raw_Field> = Vec::new();

				if let Fields::Named(Named) = &Struct.fields {
					for Field in &Named.named {
						let Some(Ident) = &Field.ident else {
							continue;
						};

						let Field_Serde = Parse_Serde(&Field.attrs);

						if Field_Serde.Skip || Field_Serde.Skip_Serializing {
							continue;
						}

						let Rust_Name = Ident.to_string();

						let Wire_Name =
							Field_Serde.Rename.clone().unwrap_or_else(|| {
								Wire_Field(
									&Rust_Name,
									Serde.Rename_All.as_deref(),
								)
							});

						let (Type, Optional, Nullable) = Unwrap_Option(
							Raw_Type_Of(&Field.ty),
							Field_Serde.Skip_Serializing_If.as_deref(),
						);

						Fields.push(Raw_Field {
							Name: Rust_Name,
							Wire_Name,
							Aliases: Field_Serde.Aliases.clone(),
							Optional,
							Nullable,
							Flatten: Field_Serde.Flatten,
							Type,
						});
					}
				}

				Items.push(Raw_Item {
					Family: Family.to_string(),
					Key: Key.join("::"),
					Module: Module.to_vec(),
					Name,
					Kind: Item_Kind::Struct,
					Fields,
					Variants: Vec::new(),
					Transparent: Serde.Transparent,
					Tagged: Serde.Tagged,
				});
			},

			Item::Enum(Enum) => {
				if Is_Test(&Enum.attrs) {
					continue;
				}

				let Serde = Parse_Serde(&Enum.attrs);

				let Name = Enum.ident.to_string();

				let mut Key = Module.to_vec();

				Key.push(Name.clone());

				let mut Variants: Vec<Raw_Variant> = Vec::new();

				for Variant in &Enum.variants {
					let Variant_Serde = Parse_Serde(&Variant.attrs);

					if Variant_Serde.Skip || Variant_Serde.Skip_Serializing {
						continue;
					}

					let Rust_Name = Variant.ident.to_string();

					let Wire_Name =
						Variant_Serde.Rename.clone().unwrap_or_else(|| {
							Wire_Variant(
								&Rust_Name,
								Serde.Rename_All.as_deref(),
							)
						});

					Variants.push(Raw_Variant {
						Name: Rust_Name,
						Wire_Name,
						Aliases: Variant_Serde.Aliases.clone(),
						Payload: match &Variant.fields {
							Fields::Unnamed(Unnamed) => {
								Unnamed
									.unnamed
									.first()
									.map(|Each| Raw_Type_Of(&Each.ty))
							},

							_ => None,
						},
					});
				}

				Items.push(Raw_Item {
					Family: Family.to_string(),
					Key: Key.join("::"),
					Module: Module.to_vec(),
					Name,
					Kind: Item_Kind::Enum,
					Fields: Vec::new(),
					Variants,
					Transparent: false,
					Tagged: Serde.Tagged,
				});
			},

			Item::Mod(Mod) => {
				if Is_Test(&Mod.attrs) {
					continue;
				}

				let Name = Mod.ident.to_string();

				if Name == "Test" || Name == "Tests" {
					continue;
				}

				let mut Next = Module.to_vec();

				Next.push(Name.clone());

				if let Some((_, Content)) = &Mod.content {
					for Child in Content {
						match Child {
							Item::Struct(Struct) => {
								if Is_Test(&Struct.attrs) {
									continue;
								}

								let Serde = Parse_Serde(&Struct.attrs);

								let Item_Name = Struct.ident.to_string();

								let mut Key = Next.clone();

								Key.push(Item_Name.clone());

								let mut Fields: Vec<Raw_Field> = Vec::new();

								if let Fields::Named(Named) = &Struct.fields {
									for Field in &Named.named {
										let Some(Ident) = &Field.ident else {
											continue;
										};

										let Field_Serde =
											Parse_Serde(&Field.attrs);

										if Field_Serde.Skip
											|| Field_Serde.Skip_Serializing
										{
											continue;
										}

										let Rust_Name = Ident.to_string();

										let Wire_Name = Field_Serde
											.Rename
											.clone()
											.unwrap_or_else(|| {
												Wire_Field(
													&Rust_Name,
													Serde.Rename_All.as_deref(),
												)
											});

										let (Type, Optional, Nullable) =
											Unwrap_Option(
												Raw_Type_Of(&Field.ty),
												Field_Serde
													.Skip_Serializing_If
													.as_deref(),
											);

										Fields.push(Raw_Field {
											Name: Rust_Name,
											Wire_Name,
											Aliases: Field_Serde
												.Aliases
												.clone(),
											Optional,
											Nullable,
											Flatten: Field_Serde.Flatten,
											Type,
										});
									}
								}

								Items.push(Raw_Item {
									Family: Family.to_string(),
									Key: Key.join("::"),
									Module: Next.clone(),
									Name: Item_Name,
									Kind: Item_Kind::Struct,
									Fields,
									Variants: Vec::new(),
									Transparent: Serde.Transparent,
									Tagged: Serde.Tagged,
								});
							},

							Item::Enum(Enum) => {
								if Is_Test(&Enum.attrs) {
									continue;
								}

								let Serde = Parse_Serde(&Enum.attrs);

								let Item_Name = Enum.ident.to_string();

								let mut Key = Next.clone();

								Key.push(Item_Name.clone());

								let mut Variants: Vec<Raw_Variant> = Vec::new();

								for Variant in &Enum.variants {
									let Variant_Serde =
										Parse_Serde(&Variant.attrs);

									if Variant_Serde.Skip
										|| Variant_Serde.Skip_Serializing
									{
										continue;
									}

									let Rust_Name = Variant.ident.to_string();

									let Wire_Name = Variant_Serde
										.Rename
										.clone()
										.unwrap_or_else(|| {
											Wire_Variant(
												&Rust_Name,
												Serde.Rename_All.as_deref(),
											)
										});

									Variants.push(Raw_Variant {
										Name: Rust_Name,
										Wire_Name,
										Aliases: Variant_Serde.Aliases.clone(),
										Payload: match &Variant.fields {
											Fields::Unnamed(Unnamed) => {
												Unnamed.unnamed.first().map(
													|Each| {
														Raw_Type_Of(&Each.ty)
													},
												)
											},

											_ => None,
										},
									});
								}

								Items.push(Raw_Item {
									Family: Family.to_string(),
									Key: Key.join("::"),
									Module: Next.clone(),
									Name: Item_Name,
									Kind: Item_Kind::Enum,
									Fields: Vec::new(),
									Variants,
									Transparent: false,
									Tagged: Serde.Tagged,
								});
							},

							Item::Macro(Macro) => {
								if Macro
									.mac
									.path
									.segments
									.last()
									.map(|Each| Each.ident.to_string())
									.unwrap_or_default()
									!= "DefineTargets"
								{
									continue;
								}

								let Variants = Macro_Wire_Variants(
									Macro.mac.tokens.clone(),
								);

								if Variants.is_empty() {
									continue;
								}

								let mut Key = Next.clone();

								Key.push(String::from("Enum"));

								Items.push(Raw_Item {
									Family: Family.to_string(),
									Key: Key.join("::"),
									Module: Next.clone(),
									Name: String::from("Enum"),
									Kind: Item_Kind::Enum,
									Fields: Vec::new(),
									Variants,
									Transparent: false,
									Tagged: false,
								});
							},

							Item::Use(Use) => {
								let Imports =
									Imports.entry(Next.join("::")).or_default();

								Flatten_Use_Tree(
									&Use.tree,
									&[],
									&Next,
									Imports,
								);
							},

							_ => {},
						}
					}

					let _ = Dir.join(&Name);
				} else {
					if let Some(Path_Attribute) =
						Mod.attrs.iter().find_map(|Attr| {
							if !Attr.path().is_ident("path") {
								return None;
							}

							match &Attr.meta {
								syn::Meta::NameValue(Value) => {
									match &Value.value {
										syn::Expr::Lit(Expr) => {
											match &Expr.lit {
												Lit::Str(Text) => {
													Some(Text.value())
												},

												_ => None,
											}
										},

										_ => None,
									}
								},

								_ => None,
							}
						}) {
						let Candidate_File = File
							.parent()
							.unwrap_or_else(|| Path::new(""))
							.join(Path_Attribute);

						let Next_Dir = {
							let Parent = Candidate_File
								.parent()
								.unwrap_or_else(|| Path::new(""));

							if Candidate_File
								.file_name()
								.and_then(|Each| Each.to_str())
								== Some("mod.rs")
							{
								Parent.to_path_buf()
							} else {
								match Candidate_File.file_stem() {
									Some(Stem) => Parent.join(Stem),

									None => Parent.to_path_buf(),
								}
							}
						};

						if Candidate_File.is_file() {
							Fn(
								Family,
								&Candidate_File,
								&Next_Dir,
								&Next,
								Items,
								Imports,
								Depth + 1,
							)?;
						}
					} else {
						let Candidate_File = Dir.join(format!("{Name}.rs"));

						let Candidate_Mod = Dir.join(&Name).join("mod.rs");

						let Next_Dir = Dir.join(&Name);

						if Candidate_File.is_file() {
							Fn(
								Family,
								&Candidate_File,
								&Next_Dir,
								&Next,
								Items,
								Imports,
								Depth + 1,
							)?;
						} else if Candidate_Mod.is_file() {
							Fn(
								Family,
								&Candidate_Mod,
								&Next_Dir,
								&Next,
								Items,
								Imports,
								Depth + 1,
							)?;
						}
					}
				}
			},

			_ => {},
		}
	}

	Ok(())
}

use std::path::Path;

use bbtree::unsync::BBTreeMap;
use syn::{Fields, Item, Lit, Type, parse::Parser as _};

use crate::DTO::{
	Manifest::Family::ManifestFamilyRow as Family,
	Model::Item_Kind::ModelItem_Kind as Item_Kind,
	Parse::{
		Flatten_Use_Tree::Fn as Flatten_Use_Tree,
		Is_Test::Fn as Is_Test,
		Macro_Wire_Variants::Fn as Macro_Wire_Variants,
		Parse_Serde::Fn as Parse_Serde,
	},
	Raw::{
		Raw_Field::RawRaw_Field as Raw_Field,
		Raw_Item::RawRaw_Item as Raw_Item,
		Raw_Variant::RawRaw_Variant as Raw_Variant,
	},
	Resolve::{
		Raw_Type_Of::Fn as Raw_Type_Of,
		Unwrap_Option::Fn as Unwrap_Option,
	},
	Wire::Name::{
		Wire_Field::Fn as Wire_Field,
		Wire_Variant::Fn as Wire_Variant,
	},
};
