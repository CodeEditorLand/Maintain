//! # Build::Resolution::Variant::Shell::Shell_Page: The shell page a shell variant emits.

/// The shell page a shell variant emits, read from the one canonical shell
/// table (`Common::Domain::RouteShell::Table::Shell_Page_Of`); an unknown
/// shell uses the Mountain page.
pub(crate) fn Fn(Shell: &str) -> String {
	Common::Domain::RouteShell::Table::Shell_Page_Of(Shell).to_string()
}

use self::Fn as Shell_Page;
