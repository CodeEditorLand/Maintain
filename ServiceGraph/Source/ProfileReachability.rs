//! # ServiceGraph::ProfileReachability: per-profile prune candidates and disabled impact
//!
//! ## Contract
//!
//! - `Fn(Validation, Profile) -> ProfileResult::ServiceGraphProfileResult`: a
//!   service is reachable when its fact `Side` is `both`, listed in
//!   `ReachableSides`, or `unknown` with `IncludeUnknown`. `pruneCandidates`
//!   are the zero-dependent services reachable on those sides; `disabledImpact`
//!   is `DisabledImpact::Fn` over `DisabledModules` (empty when no module is
//!   disabled).
//!
//! ## Limits
//!
//! - Caller supplies the profile selection; no build profile/feature matrix is
//!   read here.

/// Per-profile reachability over a validation result.
pub fn Fn(
	Validation: &crate::Result::ServiceGraphResultRow,

	Profile: &crate::Profile::ServiceGraphProfile,
) -> crate::ProfileResult::ServiceGraphProfileResult {
	let Sides: Vec<String> = Profile
		.ReachableSides
		.iter()
		.map(|Side| Side.trim().to_lowercase())
		.filter(|Side| !Side.is_empty())
		.collect();

	let Reachable = |Side: &str| {
		Side == "both"
			|| Sides.iter().any(|Each| Each == Side)
			|| (Side == "unknown" && Profile.IncludeUnknown)
	};

	let DisabledImpact = match Profile.DisabledModules.is_empty() {
		true => Vec::new(),

		false => {
			crate::DisabledImpact::Fn(
				&Validation.Graph,
				&Profile.DisabledModules,
			)
		},
	};

	let PruneCandidates = Validation
		.Analysis
		.Unused
		.iter()
		.filter(|Service| Reachable(&Service.side))
		.map(|Service| {
			crate::ProfileResult::PruneCandidate {
				id: Service.id.clone(),

				module: Service.module.clone(),

				side: Service.side.clone(),

				registrations: Service.registrations.clone(),
			}
		})
		.collect();

	crate::ProfileResult::ServiceGraphProfileResult {
		reachableSides: Sides,

		pruneCandidates: PruneCandidates,

		disabledImpact: DisabledImpact,
	}
}
