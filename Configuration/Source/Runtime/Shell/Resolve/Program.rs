//! # Runtime::Shell::Resolve::Program: the POSIX shell a `.sh` child runs under

/// The POSIX shell a `.sh` child runs under.
pub fn Fn() -> String {

	match super::Found::Fn() {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => String::from("sh"),
	}
}
