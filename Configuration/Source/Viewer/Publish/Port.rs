//! # Viewer::Publish::Port: the port the document exposes

/// The port the document exposes, read from its own `EXPOSE` line.
pub(in crate::Viewer::Publish) fn Fn() -> Result<String, String> {

	for Line in Dockerfile.lines() {
		match Line.trim().strip_prefix("EXPOSE ") {
			Some(Value) => {
				return Ok(Value.trim().to_string());
			},

			None => {},
		}
	}

	Err(String::from("Dockerfile: no `EXPOSE` line states the port"))
}

use super::Assets::Dockerfile::Const as Dockerfile;
