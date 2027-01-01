//! # Console::List_Services: Print the derived services, optionally filtered by a substring, first 24.
//!
//! ## Contract
//!
//! - `Fn`: Print the derived services, optionally filtered by a substring,
//!   first 24.
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// Print the derived services, optionally filtered by a substring, first 24.
pub fn Fn(Path: &std::path::Path, Filter: Option<&str>) -> Result<(), String> {
	let Rows = Store::Contract::Service::Read(Path)?;

	let Filtered: Vec<_> = Rows
		.iter()
		.filter(|Each| {
			Filter.map(|Needle| Each.ID.contains(Needle)).unwrap_or(true)
		})
		.collect();

	println!("{} service(s)", Filtered.len());

	for Each in Filtered.iter().take(24) {
		println!(
			"  {:<40} {:<10} {:<8} {}",
			Each.ID, Each.Symbol, Each.Side, Each.Module
		);
	}

	Ok(())
}
