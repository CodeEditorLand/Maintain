//! # Build::Resolution::Route::Preset::Presets: Wind route preset names from the one canonical route owner.

/// The Wind route preset names, sorted.
///
/// Derived from the one canonical route owner
/// (`Common::Domain::Route::Routes::All_Presets::Fn`, the 23 `Presets::Const::Const` rows
/// plus `Extra_Presets`) instead of reading a generated TypeScript table at
/// runtime or keeping a parallel fallback list.
pub fn List() -> &'static [String] {
	static LIST: OnceLock<Vec<String>> = OnceLock::new();

	LIST.get_or_init(|| {
		let mut Names: Vec<String> =
			Common::Domain::Route::Routes::All_Presets::Fn()
				.into_iter()
				.map(|Each| Each.Name.to_string())
				.collect();

		Names.sort();

		Names
	})
}

use std::sync::OnceLock;
