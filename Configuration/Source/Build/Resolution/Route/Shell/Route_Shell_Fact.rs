//! # Build::Resolution::Route::Shell::Route_Shell_Fact: Load the reflected route shell rows from the knowledge store once.

/// Candidate locations of the knowledge store holding the typed
/// `Store::Upstream::RouteShell` rows relative to the process cwd (the
/// Maintain binary runs at the Land root or `Element/Maintain`).
const FACT_PATHS:[&str; 3] = [
	"../Target/Knowledge.redb",

	"Target/Knowledge.redb",

	"../../Target/Knowledge.redb",
];

/// Load the reflected route shell rows from the knowledge store once.
///
/// An absent or unreadable store or an empty `Upstream::RouteShell` table
/// yields an empty slice so the callers fall back to the canonical
/// Common::Domain::RouteShell::Table fallback table;
/// a single warning is printed. No JSON fact file is read. The one `OnceLock`
/// cache lives here; `Shells` and `Shell_Routes` derive from this owner.
pub(crate) fn Fn() -> &'static [Common::RouteShell::Row::Row] {

	static FACT:OnceLock<Vec<Common::RouteShell::Row::Row>> = OnceLock::new();

	FACT.get_or_init(|| {
		let Ok(CWD) = std::env::current_dir() else {
			Hosted::BestEffort_Stderr!(
				"Build::Resolution::Route: cannot read cwd; using authored shell table fallback"
			);

			return Vec::new();
		};

		for Relative in FACT_PATHS {
			let At = CWD.join(Relative);

			if !At.is_file() {
				continue;
			}

			match Store::Upstream::RouteShell::Read(&At) {
				Ok(Rows) if !Rows.is_empty() => {
					return Rows
						.into_iter()
						.map(|Each| Common::RouteShell::Row::Row {
							Variant:Each.Variant,

							Page:Each.Page,

							RouteID:Each.RouteID,

							Routes:Each.Routes,

							Boot:Each.Boot,

							PackName:Each.PackName,

							Desktop:Each.Desktop,

							Origin:Each.Origin,
						})
						.collect();
				},

				Ok(_) => {
					Hosted::BestEffort_Stderr!(
						"Build::Resolution::Route: {} route shell table is empty; using authored shell table fallback",

						At.display()
					);

					return Vec::new();
				},

				Err(Cause) => {
					Hosted::BestEffort_Stderr!(
						"Build::Resolution::Route: {} unreadable as route shell rows ({Cause}); using authored shell table fallback",

						At.display()
					);

					return Vec::new();
				},
			}
		}

		Hosted::BestEffort_Stderr!(
			"Build::Resolution::Route: knowledge store with route shell rows not found from {}; using authored shell table fallback",

			CWD.display()
		);

		Vec::new()
	})
}

use std::sync::OnceLock;
