//! # DeriveHandler::Handler::Extract::Read::WireOf: derive the wire name from one ARRT module path (`Commands::Execute` -> `commands:execute`, `Terminal::TerminalCreate` -> `terminal:create`)
//!
//! ## Contract
//!
//! - `Fn`: derive the wire name from one ARRT module path
//!   (`Commands::Execute` -> `commands:execute`, `Terminal::TerminalCreate`
//!   -> `terminal:create`).
//!
//! ## Limits
//!
//! - One leaf of `DeriveHandler::Handler::Extract::Read`; the parent module
//!   owns the shared contract.

/// Derive the wire name from one ARRT module path (`Commands::Execute` ->
/// `commands:execute`, `Terminal::TerminalCreate` -> `terminal:create`).
pub fn Fn(Module: &str) -> String {
	let Segments: Vec<&str> = Module.split("::").collect();

	let mut Out = String::new();

	for (Index, Segment) in Segments.iter().enumerate() {
		if Index == 0 {
			let mut Chars = Segment.chars();

			if let Some(First) = Chars.next() {
				Out.extend(First.to_lowercase());

				Out.push_str(Chars.as_str());
			}

			continue;
		}

		let Stripped = if Index == 1 {
			Segment.strip_prefix(Segments[0]).unwrap_or(Segment)
		} else {
			Segment
		};

		let Stripped = if Stripped.is_empty() { Segment } else { Stripped };

		Out.push(':');

		let mut Chars = Stripped.chars();

		if let Some(First) = Chars.next() {
			Out.extend(First.to_lowercase());

			Out.push_str(Chars.as_str());
		}
	}

	Out
}
