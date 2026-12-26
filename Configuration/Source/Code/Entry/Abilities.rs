//! # Code::Entry::Abilities: print every registered Console form
//!
//! ## Contract
//!
//! - `Fn()`: print every registered Console form with its class and help text.
//!
//! ## Limits
//!
//! - One leaf of `Code::Entry`; the parent module owns the shared contract.

/// Print every registered Console form with its class and help text.
pub(crate) fn Fn() {

	println!("code mode: any command/form below; `;` chains them on one line:");

	for (Name, Class, Help) in crate::Console::Commands::FORMS {
		println!("  {Name:<14} {}  {Help}", Class.Name());
	}
}
