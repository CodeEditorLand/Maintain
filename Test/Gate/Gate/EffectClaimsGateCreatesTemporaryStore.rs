//! # Test::Gate::Gate::EffectClaimsGateCreatesTemporaryStore: The effect-claims gate creates its temporary store directory before writing.

/// The effect-claims gate creates its temporary store directory before writing
/// and cleans it up afterwards.
#[test]
fn Fn() {
	let Root = Runtime::Root::Fn::Fn().expect("Land root");

	let Prefix = format!("MountainEffectClaimsCheck-{}-", std::process::id());

	let Outcome =
		LibraryMaintain::Gate::Check::Surface::Mountain_Effect_Claims_Check::Fn(
		);

	assert!(
		Outcome.is_ok(),
		"effect claims gate must create its temporary store directory: {:?}",
		Outcome.err()
	);

	let Leftover:Vec<String> = std::fs::read_dir(Root.join("Target"))
		.expect("Target directory")
		.filter_map(Result::ok)
		.map(|Each| Each.file_name().to_string_lossy().into_owned())
		.filter(|Name| Name.starts_with(&Prefix))
		.collect();

	assert!(
		Leftover.is_empty(),
		"effect claims gate left temporary stores behind: {Leftover:?}"
	);
}
