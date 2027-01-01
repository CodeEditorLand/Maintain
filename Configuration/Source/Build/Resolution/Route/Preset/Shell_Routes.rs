//! # Build::Resolution::Route::Preset::Shell_Routes: The shell -> representative Wind route id pairs from the reflected fact

/// The shell -> representative Wind route id pairs from the reflected fact
/// (the one canonical fallback table `Common::Domain::RouteShell::Fallback`
/// when the store rows are absent/unreadable). The one `OnceLock` cache lives
/// here; `Shells` and `Route_Of` derive from this owner.
pub(crate) fn Fn() -> &'static [(String, &'static str)] {

	static ROUTES:OnceLock<Vec<(String, &'static str)>> = OnceLock::new();

	ROUTES.get_or_init(|| {
		let Fact = Route_Shell_Fact();

		if Fact.is_empty() {
			return Common::Domain::RouteShell::Fallback()
				.into_iter()
				.map(|(Shell, Route)| (Shell.to_string(), Route))
				.collect();
		}

		Fact.iter()
			.map(|Row| {
				(
					Row.Variant.clone(),

					Box::leak(Row.RouteID.clone().into_boxed_str())
						as &'static str,
				)
			})
			.collect()
	})
}

use std::sync::OnceLock;

use super::super::Shell::Route_Shell_Fact::Fn as Route_Shell_Fact;
