//! # Test::Knowledge::SampledExtractorContract::Support::Files: Every product `.ts`/`.tsx` file mentioning `Needle`, sorted by relative

/// Every product `.ts`/`.tsx` file mentioning `Needle`, sorted by relative
/// path.
pub(crate) fn Fn(Needle:&str) -> Vec<(PathBuf, String)> {

	let Source = crate::Support::Upstream::Fn();

	let mut Out:Vec<(PathBuf, String)> = Vec::new();

	for Entry in walkdir::WalkDir::new(&Source) {
		let Ok(Entry) = Entry else {
			continue;
		};

		if !Entry.file_type().is_file() {
			continue;
		}

		let Path = Entry.path();

		let Extension = Path.extension().and_then(|Each| Each.to_str());

		if Extension != Some("ts") && Extension != Some("tsx") {
			continue;
		}

		let Ok(Relative) = Path.strip_prefix(&Source) else {
			continue;
		};

		let Relative = Relative.to_string_lossy().replace('\\', "/");

		if crate::Support::IsTest::Fn(&Relative) {
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		if Text.contains(Needle) {
			Out.push((Path.to_path_buf(), Relative));
		}
	}

	Out.sort_by(|Left, Right| Left.1.cmp(&Right.1));

	Out
}

use std::path::PathBuf;

use LibraryMaintain::Derive::{
	Command::Extract as CommandExtract,
	Registration::Extract as RegistrationExtract,
};
