//! # Console::List_Commands: Print the derived commands, optionally filtered by a substring, first 24.
//!
//! ## Contract
//!
//! - `Fn`: Print the derived commands, optionally filtered by a substring,
//!   first 24.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Print the derived commands, optionally filtered by a substring, first 24.
pub fn Fn(Path:&std::path::Path, Filter:Option<&str>) -> Result<(), String> {

	let Rows = Store::Contract::Command::Read(Path)?;

	let Filtered:Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.ID.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} command(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<48} {:<8} {}:{}",

			Each.ID,

			Each.Side,

			Each.Module,

			Each.Line.unwrap_or(0)
		);
	}

	Ok(())
}
