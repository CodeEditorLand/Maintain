//! # Console::State: Print one `Family Count` pair per store family on one line.
//!
//! ## Contract
//!
//! - `Fn`: Print one `Family Count` pair per store family on one line.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Print one `Family Count` pair per store family on one line.
pub fn Fn(Path: &std::path::Path) -> Result<(), String> {
	let mut Parts: Vec<String> = Vec::new();

	let Snapshot = match Path.is_file() {
		true => Some(Store::Foundation::Family::Snapshot::Fn(Path)?),

		false => None,
	};

	for One in Store::Foundation::Family::All::Fn() {
		let Name = One.Name();

		let Count = match &Snapshot {
			Some(Snapshot) => Snapshot.Count(&Name)?,

			None => 0,
		};

		Parts.push(format!("{Name} {Count}"));
	}

	println!("{}", Parts.join(" "));

	Ok(())
}
