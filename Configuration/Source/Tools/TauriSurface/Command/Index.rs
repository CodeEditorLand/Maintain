//! # Tools::TauriSurface::Command::Index: index every `#[tauri::command]` definition under Mountain's source tree by Rust function name.
//!
//! ## Contract
//!
//! - `Fn`: Index every `#[tauri::command]` definition under Mountain's source tree by Rust function name.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared contract.

/// Index every `#[tauri::command]` definition under Mountain's source tree by
/// Rust function name.
pub fn Fn(
	Root: &std::path::Path,

	SourceRoot: &std::path::Path,
) -> Result<BBTreeMap<String, Vec<CommandDefinition>>, String> {
	Hosted::Scan::Cache::Bind(Root);

	let mut Index: BBTreeMap<String, Vec<CommandDefinition>> = BBTreeMap::new();

	let Files = WalkFiles(
		SourceRoot,
		&["rs"],
		&["Generated", "Test", "Documentation", "Target"],
	)?;

	let RenameRegex = Hosted::Regex::Compile::Fn(r#"\brename\s*=\s*"([^"]+)""#)
		.expect("rename regex is valid");

	let CommandRegex = Hosted::Regex::Compile::Fn(
		r#"(?s)#\[\s*(?:tauri::)?command(?:\s*\(([^)]*)\))?\s*\]\s*(?:(?:///[^\n]*|#\[[^\]]*\])\s*)*(?:pub(?:\s*\([^)]*\))?\s+)?(?:async\s+)?fn\s+([A-Za-z_][A-Za-z0-9_]*)"#,
	)
	.expect("command regex is valid");

	for File in Files {
		let Relative = Hosted::Path::Relative_Or::Fn(Root, &File);

		let Parsed = Hosted::Scan::File::Parsed::<Vec<(String, String)>>(
			"tauri-command-definitions",
			&File,
			|Text| {
				let mut Definitions: Vec<(String, String)> = Vec::new();

				if let Ok(Parsed) = syn::parse_file(Text) {
					struct Collector {
						Definitions: Vec<(String, String)>,
					}

					impl<'ast> syn::visit::Visit<'ast> for Collector {
						fn visit_item_fn(&mut self, Node: &'ast syn::ItemFn) {
							for Attr in &Node.attrs {
								if !IsCommandAttribute(Attr) {
									continue;
								}

								let Fn_Name = Node.sig.ident.to_string();

								let mut Wire = Fn_Name.clone();

								if matches!(&Attr.meta, syn::Meta::List(_)) {
									let _ = Attr.parse_nested_meta(|Meta| {
										if Meta.path.is_ident("rename") {
											Wire = {
												let Eliminated: syn::LitStr =
													Meta.value()?.parse()?;

												Eliminated
											}
											.value();
										}

										Ok(())
									});
								}

								self.Definitions.push((Fn_Name, Wire));
							}

							syn::visit::visit_item_fn(self, Node);
						}
					}

					let mut Collector = Collector { Definitions: Vec::new() };

					syn::visit::Visit::visit_file(&mut Collector, &Parsed);

					Definitions = Collector.Definitions;
				} else {
					for Capture in CommandRegex.captures_iter(Text) {
						let Fn_Name = Capture[2].to_string();

						let Wire = RenameRegex
							.captures(
								Capture
									.get(1)
									.map(|Each| Each.as_str())
									.unwrap_or(""),
							)
							.map(|Each| Each[1].to_string())
							.unwrap_or_else(|| Fn_Name.clone());

						Definitions.push((Fn_Name, Wire));
					}
				}

				Definitions
			},
		);

		let Ok(Definitions) = Parsed else {
			continue;
		};

		for (Fn_Name, Wire) in Definitions.iter() {
			Index.entry(Fn_Name.clone()).or_default().push(CommandDefinition {
				Wire: Wire.clone(),

				File: Relative.clone(),
			});
		}
	}

	Ok(Index)
}

use bbtree::unsync::BBTreeMap;

use crate::Tools::TauriSurface::Command::Parse::Attribute::Fn as IsCommandAttribute;
use crate::Tools::TauriSurface::Command::Row::CommandDefinition::Struct as CommandDefinition;
use crate::Tools::TauriSurface::Webview::WalkFiles::Fn as WalkFiles;
