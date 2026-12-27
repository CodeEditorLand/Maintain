//! # ServiceGraph::DisabledImpact: services a disabled module set would stop providing
//!
//! ## Contract
//!
//! - `Fn(Graph, Modules) -> Vec<DisabledImpactEntry::Struct>`: normalize each
//!   module (`.js` -> `.ts`, ensure `vs/` prefix), find services whose every
//!   static registrant lies in the disabled set while consumers outside the set
//!   remain, and return one entry per such service sorted by service id.
//!
//! ## Limits
//!
//! - Static registrations only; dynamic registrants are not considered.

/// Services left without registrant by disabling `Modules` while outside
/// consumers remain.
pub fn Fn(
	Graph:&crate::ServiceGraph::Graph::Struct,
	Modules:&[String],
) -> Vec<crate::ServiceGraph::DisabledImpactEntry::Struct> {
	let Disabled:std::collections::BTreeSet<String> =
		Modules.iter().map(|Each| Normalize(Each)).collect();

	let mut Affected:Vec<(String, std::collections::BTreeSet<String>)> =
		Vec::new();

	for Registration in &Graph.Registrations {
		if !Disabled.contains(&Registration.registrant) {
			continue;
		}

		if let Some(Entry) =
			Affected.iter_mut().find(|Each| Each.0 == Registration.service)
		{
			Entry.1.insert(Registration.registrant.clone());
		} else {
			let mut Registrants = std::collections::BTreeSet::new();

			Registrants.insert(Registration.registrant.clone());

			Affected.push((Registration.service.clone(), Registrants));
		}
	}

	let mut Impact = Vec::new();

	for (Service, DisabledRegistrants) in Affected {
		let AllRegistrants = Graph
			.RegistrantsByID
			.get(&Service)
			.map(|Each| Each.as_slice())
			.unwrap_or(&[]);

		let Remaining = AllRegistrants
			.iter()
			.filter(|Registration| !Disabled.contains(&Registration.registrant))
			.count();

		if Remaining > 0 {
			continue;
		}

		let Outside:std::collections::BTreeSet<String> = Graph
			.Consumers
			.iter()
			.filter(|Consumer| {
				Consumer.Service.split('@').next().unwrap_or("")
					== Service.as_str()
					&& !Disabled.contains(&Consumer.Module)
			})
			.map(|Consumer| Consumer.Module.clone())
			.collect();

		if Outside.is_empty() {
			continue;
		}

		Impact.push(crate::ServiceGraph::DisabledImpactEntry::Struct {
			service:Service,

			registrants:DisabledRegistrants.into_iter().collect(),

			consumersOutside:Outside.into_iter().collect(),
		});
	}

	Impact.sort_by(|Left, Right| Left.service.cmp(&Right.service));

	Impact
}

fn Normalize(Module:&str) -> String {
	let mut Result = crate::ServiceGraph::NormalizePath::Fn(Module);

	if Result.ends_with(".js") {
		let Length = Result.len();

		Result.truncate(Length - 3);

		Result.push_str(".ts");
	}

	if !Result.starts_with("vs/") {
		Result = format!("vs/{Result}");
	}

	Result
}
