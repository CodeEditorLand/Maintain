//! # Runtime::Shell::Resolve::Present: whether a child needs an explicit PATH

/// Whether a child needs an explicit `PATH`.
pub fn Fn() -> bool {

	super::Directory::Fn().is_some()

		|| (cfg!(windows) && std::env::var_os("PATH").is_some())
}
