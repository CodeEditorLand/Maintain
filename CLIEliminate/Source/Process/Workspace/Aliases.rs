//! # CLIEliminate::Process::Workspace::Aliases: package export maps and tsconfig path aliases
//!
//! ## Contract
//!
//! - `Fn(Root:&Path) -> Vec<Alias::Rule>`: read the root and each
//!   `Element/*` `package.json` and `tsconfig*.json`, map them through
//!   `Eliminate::Stage::TypeScript::Propagate::Alias::Package` and
//!   `Alias::Tsconfig` with the manifest directory as the anchor, and return
//!   the combined rules.
//!
//! ## Limits
//!
//! - Unreadable directories, manifests and malformed JSON contribute no rules.
//! - Non-recursive discovery under `Root` and `Root/Element`.

/// Package and tsconfig alias rules of one workspace root.
pub(in crate::Process) fn Fn(
	Root: &std::path::Path,
) -> Vec<Eliminate::Stage::TypeScript::Propagate::Alias::Rule> {
	let mut Rules = Vec::new();

	let mut Directories: Vec<std::path::PathBuf> = vec![Root.to_path_buf()];

	if let Ok(Entries) = std::fs::read_dir(Root.join("Element")) {
		for Entry in Entries.flatten() {
			match Entry.file_type() {
				Ok(Kind) => {
					match Kind.is_dir() {
						true => Directories.push(Entry.path()),

						false => {},
					}
				},

				Err(_) => {},
			}
		}
	}

	for Directory in Directories {
		let Ok(Entries) = std::fs::read_dir(&Directory) else {
			continue;
		};

		let Encoded = super::Path::Encode(&Directory);

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			let Some(Name) = Path.file_name().and_then(|Each| Each.to_str())
			else {
				continue;
			};

			let Package = Name == "package.json";

			let Tsconfig = Name.starts_with("tsconfig") && Name.ends_with(".json");

			match Package || Tsconfig {
				true => {},

				false => continue,
			}

			let Ok(Text) = Hosted::Scan::File::Text(&Path) else {
				continue;
			};

			match Package {
				true => Rules.extend(
					Eliminate::Stage::TypeScript::Propagate::Alias::Package(
						&*Text, &Encoded,
					),
				),

				false => Rules.extend(
					Eliminate::Stage::TypeScript::Propagate::Alias::Tsconfig(
						&*Text, &Encoded,
					),
				),
			}
		}
	}

	Rules
}