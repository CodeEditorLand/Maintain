//! # Gate::Check::Surface::Internal::Knowledge_DCE_Route_Check: typed route dispatch decisions agree with the generated Wind helper
//!
//! ## Contract
//!
//! - `Fn`: run the typed `KnowledgeDCE` machine and, for every profile
//!   decision, check the routing facts the Wind/Sky consumers read:
//!   - `Decision.RouteDispatch` covers exactly every `ChannelRouteTier` prefix
//!     plus every Mountain-owned pin, with the tier each capability resolves to
//!     (pins forced to `Mountain`);
//!   - `Decision.Defines["__LAND_ROUTE_DISPATCH__"]` is the compact JSON
//!     literal of that dispatch table;
//!   - `Decision.NodePrefixes` / `WebSocketPrefixes` are the dispatch entries
//!     whose value is `Node`/`NodeDeferred` or `WebSocket`;
//!   - the `Plan::IPC_Tiers` row (`Tiers`, `Prefixes`,
//!     `ReachableRoutePrefixes`) lists exactly the dispatch keys and the keys
//!     whose tier is a host tier (`Contract::HostTiers`);
//!   - every `ChannelPrefix` is either dispatched or a fallback prefix;
//!   - the on-disk generated `RouteDispatch.ts` (imported by Sky's define block
//!     and `_ResolveTierForRoute.ts`) equals
//!     `KnowledgeDCE::Render::RouteDispatch(Values, Digests)`.
//! - `MUST` consume the typed `Decide::Decision` and `Values`, never the
//!   generated `Plan.json`.
//! - `MUST NOT` write; a stale helper is reported with the regeneration
//!   command.
//!
//! ## Limits
//!
//! - One leaf of `Gate::Check::Surface`; the parent module owns the shared
//!   contract.
//! - Cross-checks the Wind helper and typed dispatch; it does not parse
//!   Mountain's generated transport manifest.

/// Whether every typed profile's route dispatch matches the generated Wind
/// helper and the plan's IPC-tier view.
///
/// # Errors
///
/// Returns one joined message listing every routing disagreement, or the
/// ingest error when the authored facts cannot be read.
pub fn Fn() -> Result<(), String> {
	let LandRoot =
		::Runtime::Root::Fn::Fn().map_err(|Each| Each.to_string())?;

	let Ingested = crate::KnowledgeDCE::Ingest::Fn(&LandRoot)?;

	let Graph = crate::KnowledgeDCE::Graph::Build(&Ingested.Values);

	let Decisions =
		crate::KnowledgeDCE::Decide::DecideProfiles(&Graph, &Ingested.Values);

	let Values = &Ingested.Values;

	let mut Findings: Vec<String> = Vec::new();

	for (Name, Decision) in &Decisions.Profiles {
		let Dispatch = &Decision.RouteDispatch;

		for Prefix in Values
			.ChannelRouteTier
			.keys()
			.chain(Values.MountainOwnedRoutes.iter())
		{
			if !Dispatch.contains_key(Prefix) {
				Findings.push(format!(
					"profile `{Name}`: dispatch table is missing prefix \
					 `{Prefix}`"
				));
			}
		}

		for (Prefix, Tier) in Dispatch {
			let Pinned = Values.MountainOwnedRoutes.contains(Prefix);

			let Capability = Values.ChannelRouteTier.get(Prefix);

			if !Pinned && Capability.is_none() {
				Findings.push(format!(
					"profile `{Name}`: dispatch prefix `{Prefix}` is neither a \
					 ChannelRouteTier prefix nor a Mountain-owned pin"
				));

				continue;
			}

			let Expected = match Pinned {
				true => "Mountain".to_string(),

				false => {
					Capability
						.and_then(|Each| Decision.Tiers.get(Each))
						.cloned()
						.unwrap_or_else(|| "Mountain".to_string())
				},
			};

			if Tier != &Expected {
				Findings.push(format!(
					"profile `{Name}`: prefix `{Prefix}` dispatches to \
					 `{Tier}` but its capability resolves to `{Expected}`"
				));
			}
		}

		if Decision
			.Defines
			.get("__LAND_ROUTE_DISPATCH__")
			.and_then(|Each| Each.as_deref())
			!= Some(
				::Generator::KnowledgeDCE::JSON::Compact(
					&::Generator::KnowledgeDCE::JSON::StrMap(Dispatch),
				)
				.as_str(),
			) {
			Findings.push(format!(
				"profile `{Name}`: __LAND_ROUTE_DISPATCH__ define differs \
				 from the typed RouteDispatch table"
			));
		}

		if Decision.NodePrefixes != {
			let Eliminated: Vec<String> = Dispatch
				.iter()
				.filter(|(_, Each)| {
					Each.as_str() == "Node" || Each.as_str() == "NodeDeferred"
				})
				.map(|(Prefix, _)| Prefix.clone())
				.collect();

			Eliminated
		} {
			Findings.push(format!(
				"profile `{Name}`: NodePrefixes differ from the Node/\
				 NodeDeferred dispatch entries"
			));
		}

		if Decision.WebSocketPrefixes != {
			let Eliminated: Vec<String> = Dispatch
				.iter()
				.filter(|(_, Each)| Each.as_str() == "WebSocket")
				.map(|(Prefix, _)| Prefix.clone())
				.collect();

			Eliminated
		} {
			Findings.push(format!(
				"profile `{Name}`: WebSocketPrefixes differ from the \
				 WebSocket dispatch entries"
			));
		}

		let Row = crate::KnowledgeDCE::Plan::IPC_Tiers(Decision);

		if {
			let Eliminated: Vec<String> = Row
				.get("ReachableRoutePrefixes")
				.and_then(|Each| Each.as_array())
				.map(|Each| {
					Each.iter()
						.filter_map(|Item| Item.as_str().map(str::to_string))
						.collect()
				})
				.unwrap_or_default();

			Eliminated
		} != {
			let Eliminated: Vec<String> = Dispatch
				.iter()
				.filter(|(_, Each)| {
					::Generator::KnowledgeDCE::Contract::HostTiers
						.contains(&Each.as_str())
				})
				.map(|(Prefix, _)| Prefix.clone())
				.collect();

			Eliminated
		} {
			Findings.push(format!(
				"profile `{Name}`: ReachableRoutePrefixes differ from the \
				 host-tier dispatch entries"
			));
		}

		let Dispatch_Keys: Vec<String> = Dispatch.keys().cloned().collect();

		if {
			let Eliminated: Vec<String> = Row
				.get("Prefixes")
				.and_then(|Each| Each.as_array())
				.map(|Each| {
					Each.iter()
						.filter_map(|Item| Item.as_str().map(str::to_string))
						.collect()
				})
				.unwrap_or_default();

			Eliminated
		} != Dispatch_Keys
		{
			Findings.push(format!(
				"profile `{Name}`: IPC_Tiers.Prefixes differ from the typed \
				 RouteDispatch keys"
			));
		}

		let Fallback: BBTreeSet<&str> =
			Decision.FallbackPrefixes.iter().map(String::as_str).collect();

		for Prefix in &Values.ChannelPrefixes {
			if !Dispatch.contains_key(Prefix)
				&& !Fallback.contains(Prefix.as_str())
			{
				Findings.push(format!(
					"profile `{Name}`: channel prefix `{Prefix}` is neither \
					 dispatched nor listed in FallbackPrefixes"
				));
			}
		}
	}

	let Expected = crate::KnowledgeDCE::Render::RouteDispatch(
		&Ingested.Values,
		&Ingested.Digests,
	);

	match Hosted::Scan::File::Text(
		&LandRoot
			.join(::Generator::KnowledgeDCE::Contract::RouteDispatchGenerated),
	) {
		Ok(Text) if Text.as_ref() == Expected.as_str() => {},

		Ok(_) => {
			Findings.push(format!(
				"{} differs from KnowledgeDCE::Render::RouteDispatch; run \
				 `Maintain KnowledgeDCE` to regenerate the Wind helper Sky \
				 and _ResolveTierForRoute.ts consume",
				::Generator::KnowledgeDCE::Contract::RouteDispatchGenerated
			));
		},

		Err(Cause) => {
			Findings.push(format!(
				"{} cannot be read ({Cause}); run `Maintain KnowledgeDCE` to \
				 regenerate the Wind helper",
				::Generator::KnowledgeDCE::Contract::RouteDispatchGenerated
			));
		},
	}

	if Findings.is_empty() {
		Ok(())
	} else {
		Err(format!(
			"{} route-dispatch disagreement(s): {}",
			Findings.len(),
			Findings.join("; ")
		))
	}
}

use bbtree::unsync::BBTreeSet;
