//! # Console::Claims: the claims in the store, grouped by the Element that holds them: (Element, [(From, Kind, Variant)])
//!
//! ## Contract
//!
//! - `Fn`: the claims in the store, grouped by the Element that holds them:
//!   (Element, [(From, Kind, Variant)]).
//!
//! ## Limits
//!
//! - One leaf of `Console`; the parent module owns the shared contract.

/// The claims in the store, grouped by the Element that holds them:
/// (Element, [(From, Kind, Variant)]).
pub fn Fn(
	Store: &std::path::Path,
) -> Vec<(String, Vec<(String, String, String)>)> {
	let mut Out: Vec<(String, Vec<(String, String, String)>)> = Vec::new();

	let Ok(Rows) = ::KnowledgeCore::Claim::All::Fn(Store) else {
		return Out;
	};

	for Each in Rows {
		match Out.iter_mut().find(|(Element, _)| Element == &Each.Element) {
			Some((_, Need)) => Need.push((Each.From, Each.Kind, Each.Variant)),

			None => {
				Out.push((
					Each.Element,
					vec![(Each.From, Each.Kind, Each.Variant)],
				))
			},
		}
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Out
}
