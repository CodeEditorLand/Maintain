//! # Format::Integrity::Scan::Targets: structural preflight and post-check over format targets
//!
//! ## Contract
//!
//! - `Fn(Targets) -> Result<(), String>`: parse every Rust and
//!   TypeScript/JavaScript target in one format target list through
//!   `Integrity::Check`, dedupe the errors and return them joined.
//! - Skips targets on canonical `Boundary::Test_Path::Fn` test/fixture paths so
//!   deliberately malformed fixtures never block a format run.
//!
//! ## Limits
//!
//! - One leaf of `Format::Integrity::Scan`; the parent module owns the shared
//!   contract.

/// Parse every Rust and TypeScript/JavaScript target in one format target list.
///
/// # Errors
///
/// Returns the joined structural errors for every target that fails its
/// parser-backed check.
pub fn Fn(Targets: &[crate::Target::Struct]) -> Result<(), String> {
	let mut Errors: Vec<String> = Vec::new();

	for Target in Targets {
		let Extension = match Target
			.Path
			.extension()
			.and_then(|Each| Each.to_str())
			.map(str::to_ascii_lowercase)
		{
			Some(Each) => Each,

			None => continue,
		};

		let Is_Rust = match Extension.as_str() {
			"rs" => true,

			"ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => {
				false
			},

			_ => continue,
		};

		let Ok(Text) = Hosted::Scan::File::Text(&Target.Path) else {
			continue;
		};

		let Label = Target.Path.display().to_string();

		if ::Boundary::Test_Path::Fn(&::Hosted::Path::Slash::Fn(&Label)) {
			continue;
		}

		let Result = match Is_Rust {
			true => crate::Integrity::Check::Rust::Fn(&Label, &Text),

			false => crate::Integrity::Check::TypeScript::Fn(&Label, &Text),
		};

		if let Err(Why) = Result {
			Errors.push(Why);
		}
	}

	Errors.sort();

	Errors.dedup();

	if Errors.is_empty() {
		return Ok(());
	}

	Err(format!(
		"{} format target(s) failed structural integrity: {}",
		Errors.len(),
		Errors.join("; ")
	))
}
