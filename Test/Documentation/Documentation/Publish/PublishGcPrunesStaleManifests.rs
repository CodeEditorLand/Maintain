//! # Test::Documentation::Documentation::Publish::PublishGcPrunesStaleManifests: PublishGcPrunesStaleManifests

#[test]
fn PublishGcPrunesStaleManifests() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-gc");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	let Targets = vec![
		crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n"),

		crate::Support::Land::Element(&At, "Beta", "pub fn beta() {}\n"),

		crate::Support::Land::Element(&At, "Gamma", "pub fn gamma() {}\n"),

		crate::Support::Land::Element(&At, "Delta", "pub fn delta() {}\n"),
	];

	for Target in &Targets {
		Header::Fn(&At, &Target.Directory).expect("policy");

		fs::write(
			Target.Directory.join(Tree::Path).join("doc").join("index.html"),
			format!("<p>{}</p>", Active),
		)
		.expect("index");

		let Manifest = Publish::Manifest::Fn(&At, Target).expect("manifest");

		assert!(Publish::Cache::Record(&At, &Manifest));
	}

	let Covered = vec!["Alpha".to_string(), "Beta".to_string()];

	let Epsilon = crate::Support::Land::Element(&At, "Epsilon", "pub fn epsilon() {}\n");

	Header::Fn(&At, &Epsilon.Directory).expect("epsilon policy");

	fs::write(
		Epsilon.Directory.join(Tree::Path).join("doc").join("index.html"),
		"<p>epsilon</p>",
	)
	.expect("epsilon index");

	let Epsilon_Manifest =
		Publish::Manifest::Fn(&At, &Epsilon).expect("epsilon manifest");

	let mut Legacy = serde_json::to_value(&Epsilon_Manifest).expect("legacy value");

	Legacy.as_object_mut().expect("legacy object").remove("Cache_Policy");

	let Legacy_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Epsilon",
		&Publish::Cache::Producer(Publish::Manifest::Schema),
		&Epsilon_Manifest.Cache_Key,
	)
	.expect("legacy key");

	assert!(Hosted::Stage::Cache::Manager_Of(&At)
		.Write_At(&Legacy_Key, &Legacy, 1)
		.is_ok());

	let Outcome = Publish::Gc::Fn(&At, &Covered);

	assert_eq!(Outcome.Pruned_Manifests, 3);

	assert_eq!(
		Outcome.Pruned_Trees,
		vec!["Delta".to_string(), "Epsilon".to_string(), "Gamma".to_string()]
	);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_some());

	assert!(Publish::Cache::Expected(&At, "Beta").is_some());

	assert!(Publish::Cache::Expected(&At, "Gamma").is_none());

	assert!(Publish::Cache::Expected(&At, "Delta").is_none());

	assert!(Publish::Cache::Expected(&At, "Epsilon").is_none());

	let Again = Publish::Gc::Fn(&At, &Covered);

	assert_eq!(Again.Pruned_Manifests, 0);

	assert!(Again.Pruned_Trees.is_empty());

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::Path,
};

use ::DocumentationCore::{
	Header,
	Tree,
};

use LibraryMaintain::Documentation::Publish;
