//! # Test::Codegen::TransportManifest::Contract::Effect_Claims_Covered: Every EffectClaims row resolves or is classified.

/// Every EffectClaims row resolves or is classified.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Path = "Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs";

	let Text = crate::Support::Read::Fn(&crate::Support::Root::Fn().join(Path));

	let Claims = Relay::Source::Claims::Fn(&Text, Path).expect("effect claims");

	assert_eq!(
		Claims.len(),
		Policy::Pin::EffectClaimCount::Const,
		"effect claims"
	);

	let Names = Project::Claim::ClaimNames::Fn(&Model.Entries, &Model.Channels);

	let Classified:BTreeSet<&str> = Model
		.Classified
		.iter()
		.filter(|Each| Each.Source == "EffectClaim")
		.map(|Each| Each.ID.as_str())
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

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
	sync::OnceLock,
};

use Common::{
	IPC::{Channel as IPCChannel, SkyEvent as IPCSkyEvent},
	Transport::Manifest::{
		Entry::{ChannelKind, Kind, ShapeSource},
		Lookup,
		Validate,
	},
};
use LibraryMaintain::Build::Contract::Fact;
use LibraryMaintain::Codegen::Engine::All;
use LibraryMaintain::Codegen::Engine::Run;
use LibraryMaintain::Codegen::Engine::Verb;
use LibraryMaintain::Codegen::Output::Transport as TransportCodegen;
use Derive::Relay;
use LibraryMaintain::Derive::Transport;
use LibraryMaintain::Derive::Transport::Extract;
use LibraryMaintain::Derive::Transport::Policy;
use LibraryMaintain::Derive::Transport::Project;
