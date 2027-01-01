//! # Test::Codegen::TransportManifest::Contract::Effect_Claims_Covered: Every EffectClaims row resolves or is classified.

/// Every EffectClaims row resolves or is classified.
#[test]
fn Effect_Claims_Covered() {
	let Model = crate::Support::Model::Fn();

	let Store_Path = crate::Support::Root::Fn()
		.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Claim_Rows = Store::Upstream::EffectClaim::Read(&Store_Path)
		.expect("effect claims rows");

	let Claims: Vec<Relay::Record::Claim::RecordClaim> = Claim_Rows
		.iter()
		.map(|Row| {
			Relay::Record::Claim::RecordClaim {
				Domain: Row.Domain.clone(),

				Pattern: Row.Method.clone(),

				Kind: Row.Kind.clone(),
			}
		})
		.collect();

	let Unique: BBTreeSet<String> = Claims
		.iter()
		.map(|Claim| {
			format!("{}/{}/{}", Claim.Domain, Claim.Pattern, Claim.Kind)
		})
		.collect();

	assert_eq!(Unique.len(), Claims.len(), "EffectClaims rows are unique");

	let Names = Project::Claim::ClaimNames::Fn(&Model.Entries, &Model.Channels);

	let Classified: BBTreeSet<&str> = Model
		.Classified
		.iter()
		.filter(|Each| Each.Body.Source == "EffectClaim")
		.map(|Each| Each.Body.ID.as_str())
		.collect();

	let mut Matched = 0usize;

	let mut Unmatched = 0usize;

	for Claim in &Claims {
		let ID = format!("{}/{}/{}", Claim.Domain, Claim.Pattern, Claim.Kind);

		if Project::Claim::ClaimMatches::Fn(&Claim.Pattern, &Names) {
			assert!(
				!Classified.contains(ID.as_str()),
				"claim {ID} is both matched and classified"
			);

			Matched += 1;
		} else {
			assert!(
				Classified.contains(ID.as_str()),
				"claim {ID} is neither matched nor classified"
			);

			Unmatched += 1;
		}
	}

	assert_eq!(
		Matched + Unmatched,
		Claims.len(),
		"every claim is covered or classified"
	);

	assert_eq!(
		Classified.len(),
		Unmatched,
		"every unmatched claim is classified"
	);
}

use bbtree::unsync::BBTreeSet;
use Common::Transport::Manifest::Entry::Kind;
use ::Derive::Relay;
use ::DeriveTransport::{Transport, Transport::Project};
