//! # DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix::Collect_Suffixes: The suffix literals named in one module, narrowed to `Events` wires.
//!
//! ## Contract
//!
//! - `Fn`: the suffix literals named in one module, narrowed to strings that
//!   complete at least one `Events` wire.
//!
//! ## Limits
//!
//! - One leaf of `DeriveSkyChannel::SkyChannel::Extract::Emit::Suffix`; the
//!   parent module owns the shared contract.

/// The suffix literals named in one module, narrowed to strings that complete
/// at least one `Events` wire.
///
/// A dynamic `format!("sky://group/{}", ...)` cannot be resolved statically in
/// general; when the module names the suffixes it accepts (a match allowlist,
/// a doc contract or an explicit wire literal), expanding the prefix only to
/// those suffixes keeps an unreachable wire out of the emitter's provenance.
pub fn Fn(
	Source: &syn::File,

	Events: &[Event::ProjectEventRow],
) -> Vec<String> {
	struct LiteralCollector {
		/// Every string literal in the module, in source order.
		Raw: Vec<String>,
	}

	impl<'ast> syn::visit::Visit<'ast> for LiteralCollector {
		/// Remember one string literal (doc attributes included).
		fn visit_lit_str(&mut self, Node: &'ast syn::LitStr) {
			self.Raw.push(Node.value());

			syn::visit::visit_lit_str(self, Node);
		}
	}

	let mut Collector = LiteralCollector { Raw: Vec::new() };

	syn::visit::Visit::visit_file(&mut Collector, Source);

	let mut Suffixes: Vec<String> = Vec::new();

	for Text in &Collector.Raw {
		for Candidate in Suffix_Candidates(Text) {
			if Candidate.is_empty() || Suffixes.contains(&Candidate) {
				continue;
			}

			let Known = Events.iter().any(|Each| {
				Each.Wire
					.strip_prefix("sky://")
					.and_then(|Rest| Rest.split_once('/'))
					.map(|(_, Tail)| Tail == Candidate.as_str())
					.unwrap_or(false)
			});

			if Known {
				Suffixes.push(Candidate);
			}
		}
	}

	Suffixes
}

use ::DeriveChannel::Channel::Project::Event;

use crate::SkyChannel::Extract::Emit::Suffix::Suffix_Candidates::Fn as Suffix_Candidates;
