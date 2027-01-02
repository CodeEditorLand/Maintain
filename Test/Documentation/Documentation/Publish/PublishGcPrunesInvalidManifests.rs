//! # Test::Documentation::Documentation::Publish::PublishGcPrunesInvalidManifests: PublishGcPrunesInvalidManifests

#[test]
fn PublishGcPrunesInvalidManifests() {
	let _Serial = TestSupport::Serial::Fn();

	let At = crate::Support::Land::Fn("documentation-publish-gc-invalid");

	let _Environment = TestSupport::Environment::Cache::Fn(&At, true);

	Hosted::Stage::Reset();

	let Alpha =
		crate::Support::Land::Element(&At, "Alpha", "pub fn alpha() {}\n");

	Header::Fn(&At, &Alpha.Directory).expect("alpha policy");

	let Alpha_Doc = Alpha.Directory.join(Tree::Path).join("doc");

	fs::write(Alpha_Doc.join("index.html"), "<p>alpha-v1</p>")
		.expect("alpha index");

	let Old = Publish::Manifest::Fn(&At, &Alpha).expect("old manifest");

	assert!(Publish::Cache::Record(&At, &Old));

	fs::write(Alpha_Doc.join("index.html"), "<p>alpha-v2</p>")
		.expect("alpha index v2");

	let New = Publish::Manifest::Fn(&At, &Alpha).expect("new manifest");

	assert_ne!(Old.Cache_Key, New.Cache_Key);

	assert!(Publish::Cache::Record(&At, &New));

	assert!(Publish::Cache::Current(&At, &New));

	assert!(!Publish::Cache::Current(&At, &Old));

	assert!(
		Publish::Cache::Expected(&At, "Alpha")
			.is_some_and(|Each| Each.Cache_Key == New.Cache_Key)
	);

	let Gc = Publish::Gc::Fn(&At, &["Alpha".to_string()]);

	assert_eq!(Gc.Pruned_Manifests, 0);

	assert!(
		Publish::Cache::Expected(&At, "Alpha")
			.is_some_and(|Each| Each.Cache_Key == New.Cache_Key)
	);

	Publish::Verify::Fn(&At, &Alpha, Some(&New)).expect("alpha current");

	let Beta = crate::Support::Land::Element(&At, "Beta", "pub fn beta() {}\n");

	Header::Fn(&At, &Beta.Directory).expect("beta policy");

	let Beta_Doc = Beta.Directory.join(Tree::Path).join("doc");

	fs::write(Beta_Doc.join("index.html"), "<p>beta-v1</p>")
		.expect("beta index");

	let Beta_Old =
		Publish::Manifest::Fn(&At, &Beta).expect("beta old manifest");

	let mut Legacy = serde_json::to_value(&Beta_Old).expect("legacy value");

	Legacy.as_object_mut().expect("legacy object").remove("Cache_Policy");

	let Legacy_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Beta",
		&Producer(),
		&Beta_Old.Cache_Key,
	)
	.expect("legacy key");

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Legacy_Key, &Legacy, 1)
			.is_ok()
	);

	assert!(Publish::Cache::Expected(&At, "Beta").is_none());

	assert!(!Publish::Cache::Current(&At, &Beta_Old));

	let Gc = Publish::Gc::Fn(&At, &["Alpha".to_string(), "Beta".to_string()]);

	assert_eq!(Gc.Pruned_Manifests, 1);

	assert_eq!(Gc.Pruned_Trees, vec!["Beta".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Beta").is_none());

	let Repaired = Publish::Repair::Fn(
		&At,
		&Beta,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current tree must only re-record its manifest");
		},
	)
	.expect("repair re-record");

	assert!(!Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Beta").expect("beta expected");

	Publish::Verify::Fn(&At, &Beta, Some(&Expected)).expect("beta verified");

	let Gamma =
		crate::Support::Land::Element(&At, "Gamma", "pub fn gamma() {}\n");

	Header::Fn(&At, &Gamma.Directory).expect("gamma policy");

	let Gamma_Doc = Gamma.Directory.join(Tree::Path).join("doc");

	fs::write(Gamma_Doc.join("index.html"), "<p>gamma</p>")
		.expect("gamma index");

	let Gamma_Manifest =
		Publish::Manifest::Fn(&At, &Gamma).expect("gamma manifest");

	let Corrupt_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Gamma",
		&Producer(),
		&Gamma_Manifest.Cache_Key,
	)
	.expect("corrupt key");

	let mut Corrupt =
		serde_json::to_value(&Gamma_Manifest).expect("corrupt value");

	Corrupt.as_object_mut().expect("corrupt object").insert(
		"Cache_Key".to_string(),
		serde_json::Value::String("wrong".to_string()),
	);

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Corrupt_Key, &Corrupt, 5)
			.is_ok()
	);

	assert!(Publish::Cache::Expected(&At, "Gamma").is_none());

	let Gc = Publish::Gc::Fn(
		&At,
		&["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
	);

	assert_eq!(Gc.Pruned_Manifests, 1);

	assert_eq!(Gc.Pruned_Trees, vec!["Gamma".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Gamma").is_none());

	let Repaired = Publish::Repair::Fn(
		&At,
		&Gamma,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current tree must only re-record its manifest");
		},
	)
	.expect("repair corrupt re-record");

	assert!(!Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Gamma").expect("gamma expected");

	assert_eq!(Expected.Cache_Key, Gamma_Manifest.Cache_Key);

	Publish::Verify::Fn(&At, &Gamma, Some(&Expected)).expect("gamma verified");

	let Wrong_Tree_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Alpha",
		&Producer(),
		"wrong-tree-source",
	)
	.expect("wrong tree key");

	let Wrong_Tree =
		serde_json::to_value(&Gamma_Manifest).expect("wrong tree payload");

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Wrong_Tree_Key, &Wrong_Tree, 7)
			.is_ok()
	);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Gc = Publish::Gc::Fn(
		&At,
		&["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
	);

	assert_eq!(Gc.Pruned_Manifests, 1);

	assert_eq!(Gc.Pruned_Trees, vec!["Alpha".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Repaired = Publish::Repair::Fn(
		&At,
		&Alpha,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current tree must only re-record its manifest");
		},
	)
	.expect("repair alpha wrong-tree re-record");

	assert!(!Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Alpha").expect("alpha expected");

	Publish::Verify::Fn(&At, &Alpha, Some(&Expected))
		.expect("alpha verified after re-record");

	let Wrong_Producer_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Alpha",
		"wrong-producer",
		&Expected.Cache_Key,
	)
	.expect("wrong producer key");

	let Wrong_Producer =
		serde_json::to_value(&Expected).expect("wrong producer payload");

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Wrong_Producer_Key, &Wrong_Producer, 7)
			.is_ok()
	);

	assert!(!Publish::Cache::Current(&At, &Expected));

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Gc = Publish::Gc::Fn(
		&At,
		&["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
	);

	assert_eq!(Gc.Pruned_Manifests, 1);

	assert_eq!(Gc.Pruned_Trees, vec!["Alpha".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Repaired = Publish::Repair::Fn(
		&At,
		&Alpha,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current tree must only re-record its manifest");
		},
	)
	.expect("repair alpha wrong-producer re-record");

	assert!(!Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Alpha").expect("alpha expected");

	Publish::Verify::Fn(&At, &Alpha, Some(&Expected))
		.expect("alpha verified after producer re-record");

	let mut Wrong_Schema =
		serde_json::to_value(&Expected).expect("wrong schema payload");

	Wrong_Schema.as_object_mut().expect("wrong schema object").insert(
		"Schema".to_string(),
		serde_json::Value::String("land.documentation.publish/0".to_string()),
	);

	let Wrong_Schema_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Alpha",
		&Publish::Cache::Producer("land.documentation.publish/0"),
		&Expected.Cache_Key,
	)
	.expect("wrong schema key");

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Wrong_Schema_Key, &Wrong_Schema, 7)
			.is_ok()
	);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Gc = Publish::Gc::Fn(
		&At,
		&["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
	);

	assert_eq!(Gc.Pruned_Manifests, 1);

	assert_eq!(Gc.Pruned_Trees, vec!["Alpha".to_string()]);

	let Repaired = Publish::Repair::Fn(
		&At,
		&Alpha,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current tree must only re-record its manifest");
		},
	)
	.expect("repair alpha wrong-schema re-record");

	assert!(!Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Alpha").expect("alpha expected");

	Publish::Verify::Fn(&At, &Alpha, Some(&Expected))
		.expect("alpha verified after schema re-record");

	let Invalid_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Alpha",
		&Producer(),
		"invalid-json-source",
	)
	.expect("invalid key");

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Invalid_Key, &serde_json::json!({ "garbage":true }), 7)
			.is_ok()
	);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Gc = Publish::Gc::Fn(
		&At,
		&["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
	);

	assert_eq!(Gc.Pruned_Manifests, 1);

	assert_eq!(Gc.Pruned_Trees, vec!["Alpha".to_string()]);

	assert!(Publish::Cache::Expected(&At, "Alpha").is_none());

	let Repaired = Publish::Repair::Fn(
		&At,
		&Alpha,
		|_Root: &Path,
		 _Target: &Scope::Struct|
		 -> Type<Render::Outcome::Struct> {
			panic!("current tree must only re-record its manifest");
		},
	)
	.expect("repair alpha invalid-json re-record");

	assert!(!Repaired.Repaired);

	assert!(Repaired.Recorded);

	assert!(Repaired.Success);

	let Expected =
		Publish::Cache::Expected(&At, "Alpha").expect("alpha expected");

	Publish::Verify::Fn(&At, &Alpha, Some(&Expected))
		.expect("alpha verified after invalid-json re-record");

	let Foreign_Key = Hosted::Cache::Key::Key::Of(
		Publish::Cache::Namespace,
		"Foreign",
		&Producer(),
		"foreign-source",
	)
	.expect("foreign key");

	let Foreign_Payload =
		serde_json::to_value(&Gamma_Manifest).expect("foreign payload");

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Foreign_Key, &Foreign_Payload, 7)
			.is_ok()
	);

	let Gc = Publish::Gc::Fn(
		&At,
		&["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
	);

	assert_eq!(Gc.Pruned_Manifests, 1);

	assert_eq!(Gc.Pruned_Trees, vec!["Foreign".to_string()]);

	let Other_Key = Hosted::Cache::Key::Key::Of(
		"other-namespace",
		"Alpha",
		"foreign-producer",
		"foreign-source",
	)
	.expect("other key");

	assert!(
		Hosted::Stage::Cache::Manager_Of(&At)
			.Write_At(&Other_Key, &serde_json::json!({ "keep":true }), 7)
			.is_ok()
	);

	let Gc = Publish::Gc::Fn(
		&At,
		&["Alpha".to_string(), "Beta".to_string(), "Gamma".to_string()],
	);

	assert_eq!(Gc.Pruned_Manifests, 0);

	assert!(Gc.Pruned_Trees.is_empty());

	assert!(Hosted::Stage::Cache::Manager_Of(&At).Entries().iter().any(
		|Each| Each.Namespace == "other-namespace" && Each.Name == "Alpha"
	));

	let Records: Vec<Hosted::Stage::Record> = Hosted::Stage::Read()
		.into_iter()
		.filter(|Each| Each.Stage.starts_with("Maintain.Documentation"))
		.collect();

	let Report = LibraryMaintain::Performance::Metrics::Build::Fn(
		&LibraryMaintain::Performance::Metrics::Sample::Input::Struct {
			Stages: Records,

			..LibraryMaintain::Performance::Metrics::Sample::Input::Struct::default()
		},
	);

	let Documentation =
		Report.Documentation.as_ref().expect("documentation metrics row");

	assert_eq!(Documentation.Publish_Gc_Pruned, 7);

	let _ = fs::remove_dir_all(&At);
}

fn Producer() -> String { Publish::Cache::Producer(Publish::Manifest::Schema) }

use std::{fs, path::Path};

use ::Generator::Runtime::Error::Result::Type;
use ::DocumentationCore::{Header, Scope, Tree};
use LibraryMaintain::Documentation::{Publish, Render};
