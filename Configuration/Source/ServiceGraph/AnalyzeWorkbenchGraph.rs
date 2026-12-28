//! # ServiceGraph::AnalyzeWorkbenchGraph: unused, duplicate and dynamic-only sets
//!
//! ## Contract
//!
//! - `Fn(Graph) -> Analysis::Struct`: zero-dependent services with their
//!   registrations, consumed services with no static registrant, duplicate
//!   service ids and decorator symbols, and services with more than one
//!   registrant module.
//! - Groups keep first-appearance order; registrant lists are sorted.
//!
//! ## Limits
//!
//! - Purely derived from the graph; no policy or allowlist.

/// Derive unused, duplicate and dynamic-only service sets from the graph.
pub fn Fn(
	Graph:&crate::ServiceGraph::Graph::Struct,
) -> crate::ServiceGraph::Analysis::Struct {

	let Unused = Graph
		.Services
		.iter()
		.filter(|Service| Service.Dependents == 0)
		.map(|Service| {
			crate::ServiceGraph::Model::UnusedService {
				id:Service.ID.clone(),

				symbol:Service.Symbol.clone(),

				module:Service.Module.clone(),

				side:Service.Side.clone(),

				registrations:Graph
					.RegistrantsByID
					.get(&Service.ID)
					.map(|Rows| {
						Rows.iter()
							.map(|Registration| {
								crate::ServiceGraph::Model::UnusedRegistration {
									registrant:Registration.registrant.clone(),

									mode:Registration.mode.clone(),

									kind:Registration.kind.clone(),
								}
							})
							.collect()
					})
					.unwrap_or_default(),
			}
		})
		.collect();

	let DynamicOnly = Graph
		.Services
		.iter()
		.filter(|Service| {
			Service.Dependents > 0
				&& !Graph.RegistrantsByID.contains_key(&Service.ID)
		})
		.map(|Service| {
			crate::ServiceGraph::Model::DynamicOnlyService {
				id:Service.ID.clone(),

				symbol:Service.Symbol.clone(),

				module:Service.Module.clone(),

				side:Service.Side.clone(),

				dependents:Service.Dependents,
			}
		})
		.collect();

	let DuplicateIDs = GroupBy(&Graph.Services, |Service| Service.ID.clone());

	let DuplicateSymbols =
		GroupBy(&Graph.Services, |Service| Service.Symbol.clone());

	let mut MultiRegistrant:Vec<crate::ServiceGraph::Model::MultiRegistrant> =
		Vec::new();

	let mut Seen:std::collections::BTreeSet<String> =
		std::collections::BTreeSet::new();

	for Registration in &Graph.Registrations {
		if !Seen.insert(Registration.service.clone()) {
			continue;
		}

		let Some(Rows) = Graph.RegistrantsByID.get(&Registration.service)

		else {
			continue;
		};

		let Registrants:std::collections::BTreeSet<String> =
			Rows.iter().map(|Each| Each.registrant.clone()).collect();

		if Registrants.len() > 1 {
			MultiRegistrant.push(crate::ServiceGraph::Model::MultiRegistrant {
				service:Registration.service.clone(),

				registrants:Registrants.into_iter().collect(),
			});
		}
	}

	crate::ServiceGraph::Analysis::Struct {
		Unused,

		DynamicOnly,

		DuplicateIDs,

		DuplicateSymbols,

		MultiRegistrant,
	}
}

fn GroupBy<Pick:Fn(&crate::ServiceGraph::Model::Service) -> String>(
	Services:&[crate::ServiceGraph::Model::Service],

	Key:Pick,
) -> Vec<crate::ServiceGraph::Model::Duplicate> {

	let mut Groups:Vec<(String, Vec<&crate::ServiceGraph::Model::Service>)> =
		Vec::new();

	for Service in Services {
		let Value = Key(Service);

		if let Some(Group) = Groups.iter_mut().find(|Each| Each.0 == Value) {
			Group.1.push(Service);
		} else {
			Groups.push((Value, vec![Service]));
		}
	}

	Groups
		.into_iter()
		.filter(|Each| Each.1.len() > 1)
		.map(|(Value, Rows)| {
			crate::ServiceGraph::Model::Duplicate {
				value:Value,

				modules:Rows
					.into_iter()
					.map(|Row| {
						crate::ServiceGraph::Model::DuplicateModule {
							module:Row.Module.clone(),

							side:Row.Side.clone(),

							dependents:Row.Dependents,
						}
					})
					.collect(),
			}
		})
		.collect()
}
