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
pub fn Fn(Path:&std::path::Path) -> Result<(), String> {

	let mut Parts:Vec<String> = Vec::new();

	for One in Store::Foundation::Family::All::Fn() {
		let Count = (One.Count)(Path).unwrap_or(0);

		Parts.push(format!("{} {}", One.Name, Count));
	}

	println!("{}", Parts.join(" "));

	Ok(())
}
