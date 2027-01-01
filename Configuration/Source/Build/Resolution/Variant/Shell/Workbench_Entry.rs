//! # Build::Resolution::Variant::Shell::Workbench_Entry: The workbench entry a shell variant compiles.

/// The workbench entry a shell variant compiles, read from the one canonical
/// shell table (`Common::Domain::RouteShell::Table::Workbench_Entry_Of`); an
/// unknown shell uses the Mountain workbench entry.
pub(crate) fn Fn(Shell: &str) -> String {
	Common::Domain::RouteShell::Table::Workbench_Entry_Of(Shell).to_string()
}

use self::Fn as Workbench_Entry;
