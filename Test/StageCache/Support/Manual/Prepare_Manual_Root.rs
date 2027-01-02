//! # Test::StageCache::Support::Manual::Prepare_Manual_Root: Copy the authored Manual catalog inputs into a scratch root.

/// Copy the authored Manual catalog inputs into a scratch root.
pub(crate) fn Fn(Root: &Path) {
	let Repo = Repo_Root();

	Copy_File(
		&Repo.join(".config/land/profiles.toml"),
		&Root.join(".config/land/profiles.toml"),
	);

	Copy_File(
		&Repo.join(".vscode/land-config.json"),
		&Root.join(".vscode/land-config.json"),
	);

	for Entry in std::fs::read_dir(&Repo).expect("read repository root") {
		let Entry = Entry.expect("root entry");

		let Name = Entry.file_name().to_string_lossy().to_string();

		if Name.starts_with(".env.Land") && Entry.path().is_file() {
			Copy_File(&Entry.path(), &Root.join(&Name));
		}
	}

	Copy_Directory(
		&Repo.join("Element/Common/Configuration/Source/Domain/Route"),
		&Root.join("Element/Common/Configuration/Source/Domain/Route"),
	);

	Copy_Directory(
		&Repo.join("Element/Maintain/Manual/Source/Text"),
		&Root.join("Element/Maintain/Manual/Source/Text"),
	);

	Copy_File(
		&Repo.join("Element/Mountain/app-icon.svg"),
		&Root.join("Element/Mountain/app-icon.svg"),
	);

	Copy_File(
		&Repo.join("Element/Mountain/app-icon-reactor.svg"),
		&Root.join("Element/Mountain/app-icon-reactor.svg"),
	);

	Copy_File(
		&Repo.join("Element/Rest/Cargo.toml"),
		&Root.join("Element/Rest/Cargo.toml"),
	);
}

use std::path::Path;

use crate::Support::Manual::Repo_Root::Fn as Repo_Root;
use crate::Support::Manual::Copy_File::Fn as Copy_File;
use crate::Support::Manual::Copy_Directory::Fn as Copy_Directory;
