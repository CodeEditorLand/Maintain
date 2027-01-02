//! # Test::Scenario::Builtin::Orders_The_Packaged_Conformance_Scenarios: the packaged conformance scenarios order their steps and actions as declared.

/// The packaged conformance scenarios order their steps and actions as declared.
#[test]
fn Orders_The_Packaged_Conformance_Scenarios() {
	use ::Scenario::{Builtin, Model::Action};

	let SCM = Builtin::Find("conformance-scm-git-changes")
		.expect("scm scenario parses");

	let SCM_Actions: Vec<&str> =
		SCM.Steps.iter().map(|Step| Step.Action.Label()).collect();

	assert!(SCM_Actions.contains(&"packaged-launch"));

	assert!(!SCM_Actions.contains(&"git-stage"));

	assert!(!SCM_Actions.contains(&"git-unstage"));

	let Stage =
		SCM.Steps.iter().find(|Step| Step.ID == "stage").expect("stage step");

	assert_eq!(Stage.Action, Action::WorkbenchCommand);

	assert_eq!(Stage.Argument("command"), Some("git.stage"));

	assert_eq!(Stage.Argument("scm_path"), Some("src/app.js"));

	assert_eq!(
		SCM.Steps
			.iter()
			.find(|Step| Step.ID == "git-staged")
			.expect("git-staged step")
			.Argument("ready_when"),
		Some("assertions")
	);

	let Roundtrip = Builtin::Find("conformance-extension-roundtrip")
		.expect("roundtrip scenario parses");

	let Roundtrip_Index = |ID: &str| {
		Roundtrip
			.Steps
			.iter()
			.position(|Step| Step.ID == ID)
			.unwrap_or(usize::MAX)
	};

	assert!(
		Roundtrip_Index("fixture-workspace")
			< Roundtrip_Index("extension-fixture")
	);

	assert!(Roundtrip_Index("extension-fixture") < Roundtrip_Index("launch"));

	assert!(
		Roundtrip_Index("launch") < Roundtrip_Index("enable-effects-ledger")
	);

	assert!(
		Roundtrip_Index("enable-effects-ledger") < Roundtrip_Index("trigger")
	);

	assert!(Roundtrip_Index("trigger") < Roundtrip_Index("editors"));

	assert!(Roundtrip_Index("editors") < Roundtrip_Index("dismiss-dialog"));

	assert!(
		Roundtrip_Index("dismiss-dialog") < Roundtrip_Index("mountain-effects")
	);

	let Trigger = Roundtrip
		.Steps
		.iter()
		.find(|Step| Step.ID == "trigger")
		.expect("trigger step");

	assert_eq!(Trigger.Action, Action::WorkbenchCommand);

	assert_eq!(Trigger.Argument("command"), Some("land.conformance.record"));

	let Prettier = Builtin::Find("conformance-prettier-format-once")
		.expect("prettier scenario parses");

	let Prettier_Index = |ID: &str| {
		Prettier
			.Steps
			.iter()
			.position(|Step| Step.ID == ID)
			.unwrap_or(usize::MAX)
	};

	assert!(Prettier_Index("fixture-workspace") < Prettier_Index("launch"));

	assert!(Prettier_Index("launch") < Prettier_Index("open"));

	assert!(Prettier_Index("open") < Prettier_Index("format"));

	assert!(Prettier_Index("format") < Prettier_Index("editors"));

	assert!(Prettier.Steps.iter().any(|Step| {
		Step.Action == Action::Observe
			&& Step.Argument("ready_when") == Some("assertions")
	}));

	assert!(
		Prettier
			.Steps
			.iter()
			.find(|Step| Step.ID == "fixture-workspace")
			.expect("prettier fixture step")
			.Argument("modified_content")
			.unwrap_or("")
			.contains("const  value=1")
	);

	let Terminal = Builtin::Find("conformance-terminal")
		.expect("terminal scenario parses");

	assert_eq!(
		Terminal.Steps.first().map(|Step| Step.Action),
		Some(Action::PackagedLaunch)
	);

	let Terminal_Index = |ID: &str| {
		Terminal
			.Steps
			.iter()
			.position(|Step| Step.ID == ID)
			.unwrap_or(usize::MAX)
	};

	assert!(Terminal_Index("terminal-new") < Terminal_Index("terminal-send"));

	assert!(Terminal_Index("terminal-send") < Terminal_Index("terminal"));

	let Binding = Builtin::Find("conformance-package-binding")
		.expect("binding scenario parses");

	let Binding_Actions: Vec<&str> =
		Binding.Steps.iter().map(|Step| Step.Action.Label()).collect();

	assert!(Binding_Actions.contains(&"packaged-launch"));

	assert!(Binding_Actions.contains(&"package-binding"));

	let Binding_Step = Binding
		.Steps
		.iter()
		.find(|Step| Step.ID == "package-binding")
		.expect("package-binding step");

	assert_eq!(Binding_Step.Action, Action::PackageBinding);

	assert_eq!(Binding_Step.Argument("require_launch"), Some("true"));
}
