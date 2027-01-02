//! # StateAuthority::Support::Service::ServiceFacts: derive upstream service facts for the named CEL services bag keys

/// Derive upstream service facts for the named `__CEL_SERVICES__` bag keys.
pub(crate) fn Fn(
	Services: &ServicesManifest,

	Keys: &[&str],
) -> Vec<ServiceFact> {
	let Bag = Services.Interfaces.iter().find(|Row| Row.Kind == "Bag");

	Keys.iter()
		.map(|Key| {
			let Entry = Bag.and_then(|Row| {
				Row.BagKeys.iter().find(|Each| Each.Name.as_str() == *Key)
			});

			let Upstream =
				Entry.and_then(|Row| Row.Fact.as_ref()).map(|Fact| {
					ServiceUpstream {
						Table: Fact.Table.clone(),

						ID: Fact.ID.clone(),

						Symbol: Fact.Symbol.clone(),

						Module: Fact.Module.clone(),

						Line: Fact.Line.map(u64::from).unwrap_or(0),

						SourceSHA256: Fact.SourceSHA256.clone(),
					}
				});

			ServiceFact {
				BagKey: (*Key).to_string(),

				Present: Entry.is_some(),

				Upstream,
			}
		})
		.collect()
}

use ::CodegenServices::Services::Record::Manifest::Model::Struct as ServicesManifest;

use crate::Model::Fact::ServiceFact::Struct::Struct as ServiceFact;
use crate::Model::Fact::ServiceUpstream::Struct::Struct as ServiceUpstream;
