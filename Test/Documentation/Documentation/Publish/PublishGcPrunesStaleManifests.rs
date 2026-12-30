//! # Test::Documentation::Documentation::Publish::PublishGcPrunesStaleManifests: PublishGcPrunesStaleManifests

#[test]
fn Fn() {
	let _Serial = crate::Support::Land::Serial();

	let At = crate::Support::Land::Fn("documentation-publish-gc");

	let _Environment = crate::Support::Land::Isolate(&At);

	Hosted::Stage::Reset();

	let Active = Runtime::Command::Version::Fn("rustdoc", &["--version"]);

	let Active = Active.trim_start_matches("rustdoc ").trim().to_string();

	let Targets = vec![
		crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n"),

		crate::Support::Land::Element(&At, "Beta", "pub fn beta() {}\n"),

		crate::Support::Land::Element(&At, "Gamma", "pub fn gamma() {}\n"),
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

	let Outcome = Publish::Gc::Fn(&At, &Covered);

	assert_eq!(Outcome.Pruned_Manifests, 1);

	assert_eq!(Outcome.Pruned_Trees, vec!["Gamma".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_some());

	assert!(Publish::Cache::Expected(&At, "Beta").is_some());

	assert!(Publish::Cache::Expected(&At, "Gamma").is_none());

	let Again = Publish::Gc::Fn(&At, &Covered);

	assert_eq!(Again.Pruned_Manifests, 0);

	assert!(Again.Pruned_Trees.is_empty());

	let _ = fs::remove_dir_all(&At);
}

use std::{
	fs,
	path::{Path, PathBuf},
};

use LibraryMaintain::Documentation::{Header, Publish, Tree};
