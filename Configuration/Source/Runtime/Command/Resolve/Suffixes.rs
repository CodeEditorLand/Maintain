//! # Runtime::Command::Resolve::Suffixes: the suffixes tried after a bare name

/// The suffixes tried after a bare name, in lookup order.
pub(super) fn Fn(Program:&str) -> Vec<String> {

	if Std_Path::new(Program).extension().is_some() {
		return vec![String::new()];
	}

	#[cfg(windows)]
	{
		let Raw = std::env::var("PATHEXT")
			.unwrap_or_else(|_| String::from(".COM;.EXE;.BAT;.CMD"));

		let mut Out:Vec<String> = Raw
			.split(';')
			.map(|Each| Each.trim())
			.filter(|Each| !Each.is_empty())
			.map(|Each| {
				match Each.starts_with('.') {
					true => Each.to_string(),

					false => format!(".{Each}"),
				}
			})
			.collect();

		if Out.is_empty() {
			Out = [".COM", ".EXE", ".BAT", ".CMD"]
				.iter()
				.map(|Each| (*Each).to_string())
				.collect();
		}

		Out
	}

	#[cfg(not(windows))]
	{
		vec![String::new()]
	}
}

use std::path::Path as Std_Path;
