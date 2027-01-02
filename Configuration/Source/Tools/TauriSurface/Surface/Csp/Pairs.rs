//! # Tools::TauriSurface::Surface::Csp::Pairs: extract directive -> joined value pairs from a CSP object.
//!
//! ## Contract
//!
//! - `Fn`: Extract directive -> joined value pairs from a CSP object.
//!
//! ## Limits
//!
//! - One leaf of `Tools::TauriSurface`; the parent module owns the shared
//!   contract.

/// Extract directive -> joined value pairs from a CSP object.
pub(in crate::Tools::TauriSurface) fn Fn(
	Csp: &serde_json::Value,
) -> Vec<(String, String)> {
	let mut Pairs = Vec::new();

	if let Some(Object) = Csp.as_object() {
		for (Directive, Raw) in Object {
			Pairs.push((
				Directive.clone(),
				match Raw {
					serde_json::Value::String(Text) => Text.clone(),

					serde_json::Value::Array(Items) => {
						Items
							.iter()
							.map(|Each| {
								match Each {
									serde_json::Value::String(Text) => {
										Text.clone()
									},

									Other => Other.to_string(),
								}
							})
							.collect::<Vec<_>>()
							.join(" ")
					},

					Other => Other.to_string(),
				},
			));
		}
	}

	Pairs
}
