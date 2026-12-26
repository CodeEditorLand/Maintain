//! # Runtime::Command::Resolve::Fn::Fn: the resolved spelling a child should run

/// The resolved spelling a child should run, or `Program` unchanged.
pub fn Fn(Program:&str) -> String {

	match super::Path::Fn(Program) {
		Some(Path) => Path.to_string_lossy().into_owned(),

		None => Program.to_string(),
	}
}
