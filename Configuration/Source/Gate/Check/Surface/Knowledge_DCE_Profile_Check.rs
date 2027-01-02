//! # Gate::Check::Surface::Internal::Knowledge_DCE_Profile_Check: the build host resolver and every typed profile decision agree
//!
//! ## Contract
//!
//! - `Fn`: run the typed `KnowledgeDCE` machine (`Ingest::Fn` -> `Graph::Build`
//!   -> `Decide::DecideProfiles`) and, for every generated profile, resolve the
//!   build host through `Build::Resolution::Host::Resolve` (which itself
//!   consumes `KnowledgeDCE::Decide::ResolveHostOf`) with that profile's
//!   resolved environment:
//!   - `Resolution.Host` must equal `Decision.Host`;
//!   - `Resolution.EmbeddedAssets` must equal `Decision.EmbeddedAssets` and
//!     `Decision.EmbeddedAssets` must equal `Host != "Tauri-Server"` (both
//!     `Tauri` and `Tauri-Embed` embed the frontend; only the URL-loading
//!     `Tauri-Server` does not);
//!   - the host row's `FrontendDist` must be a directory (`Target/frontend`)
//!     for every host that embeds the frontend and a URL for `Tauri-Server`,
//!     and `Tauri-Server` must never report `EmbeddedAssets`;
//!   - `SchemeAssets` in the decision must equal the profile's
//!     `TierSchemeAssets`.
//! - `MUST` consume the typed `Decide::Decision` fields (`Host`,
//!   `EmbeddedAssets`, `Tiers`), never the generated `Plan.json`.
//! - `MUST NOT` write.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.
//! - Checks host/embedded/scheme decisions only; route dispatch is
//!   `Knowledge_DCE_Route_Check`.

/// Whether every typed profile's host/embedded/scheme decision matches the
/// build host resolver.
///
/// # Errors
///
/// Returns one joined message listing every mismatch, or the ingest/graph
/// error when the authored facts cannot be read.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Ingested = crate::KnowledgeDCE::Ingest::Fn(&LandRoot)?;

	let Graph = crate::KnowledgeDCE::Graph::Build(&Ingested.Values);

	let Decisions =
		crate::KnowledgeDCE::Decide::DecideProfiles(&Graph, &Ingested.Values);

	let mut Findings: Vec<String> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		let Some(Env) = Ingested.Values.ProfileEnvs.get(Name) else {
			Findings.push(format!(
				"profile `{Name}` has no resolved environment in {}",
				::Generator::KnowledgeDCE::Contract::ProfileEnvDirectory
			));

			continue;
		};

		let mut Environment: bbtree::unsync::BBTreeMap<String, String> =
			Default::default();

		for (Key, Value) in Env {
			let _ = Environment.insert(Key.clone(), Value.clone());
		}

		let Resolution = match crate::Build::Resolution::Host::Resolve::Fn(
			&Environment,
			"Mountain",
		) {
			Ok(Each) => Each,

			Err(Cause) => {
				Findings.push(format!(
					"profile `{Name}`: host resolution refused: {Cause}"
				));

				continue;
			},
		};

		if Resolution.Host != Decision.Host {
			Findings.push(format!(
				"profile `{Name}`: Build::Resolution::Host resolves `{}` but \
				 KnowledgeDCE decided `{}`",
				Resolution.Host, Decision.Host
			));
		}

		if Resolution.EmbeddedAssets != Decision.EmbeddedAssets {
			Findings.push(format!(
				"profile `{Name}`: host resolver reports EmbeddedAssets={} \
				 but KnowledgeDCE decided {}",
				Resolution.EmbeddedAssets, Decision.EmbeddedAssets
			));
		}

		let Embeds = Decision.Host != "Tauri-Server";

		if Decision.EmbeddedAssets != Embeds {
			Findings.push(format!(
				"profile `{Name}`: host `{}` embeds Target/frontend = \
				 {Embeds}, but KnowledgeDCE decided EmbeddedAssets={}",
				Decision.Host, Decision.EmbeddedAssets
			));
		}

		let URL = Resolution.FrontendDist.starts_with("http://")
			|| Resolution.FrontendDist.starts_with("https://");

		if Decision.Host == "Tauri-Server" {
			if !URL {
				Findings.push(format!(
					"profile `{Name}`: Tauri-Server host must load a URL, but \
					 frontendDist is `{}` (it would embed the frontend)",
					Resolution.FrontendDist
				));
			}

			if Decision.EmbeddedAssets {
				Findings.push(format!(
					"profile `{Name}`: Tauri-Server must not report \
					 EmbeddedAssets"
				));
			}
		} else if URL {
			Findings.push(format!(
				"profile `{Name}`: host `{}` must embed Target/frontend, but \
				 frontendDist is the URL `{}`",
				Decision.Host, Resolution.FrontendDist
			));
		}

		let Scheme = Decision
			.Tiers
			.get("SchemeAssets")
			.map(String::as_str)
			.unwrap_or("Embedded");

		let ExpectedScheme = Env
			.get("TierSchemeAssets")
			.map(String::as_str)
			.unwrap_or("Embedded");

		if Scheme != ExpectedScheme {
			Findings.push(format!(
				"profile `{Name}`: decision SchemeAssets `{Scheme}` differs \
				 from TierSchemeAssets `{ExpectedScheme}`"
			));
		}
	}

	if Findings.is_empty() {
		Ok(())
	} else {
		Err(format!(
			"{} profile host/embedded disagreement(s): {}",
			Findings.len(),
			Findings.join("; ")
		))
	}
}
