//! # Test::Provenance::Digest::StoreSelectorsDigestTheirTypedTableRows: every typed Store family selector resolves to its canonical table row digest and changes Declared::Inputs_Digest::Fn when that table changes.

/// Every typed Store family selector resolves to its canonical table row digest and changes Declared::Inputs_Digest::Fn when that table changes.
#[test]
fn StoreSelectorsDigestTheirTypedTableRows() {
	let Root = Scratch("store-selectors");

	let Store_Path = Root.join("Target/Knowledge.redb");

	std::fs::create_dir_all(Root.join("Target")).expect("target directory");

	Store::Contract::Command::Write(
		&Store_Path,
		&[Store::Contract::Command::Type {
			ID: String::from("test.command"),

			Module: String::from("vs/test.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("browser"),

			Derivation: String::from("test"),
		}],
	)
	.expect("seed command table");

	for Name in [
		"Build.Freeze",
		"Build.Lock",
		"Build.Plan",
		"Contract.Capability",
		"Contract.Channel",
		"Contract.Command",
		"Contract.Composition",
		"Contract.Condition",
		"Contract.Proxy",
		"Contract.Route",
		"Contract.Schema",
		"Contract.Selection",
		"Contract.Service",
		"Flow.Connection",
		"Flow.Hook",
		"Flow.Rail",
		"Interface.Boundary",
		"Interface.Extension",
		"Interface.ExtensionPoint",
		"Interface.Host",
		"Interface.Host.Declaration.Entry",
		"Inventory.Keybinding",
		"Inventory.Menu",
		"Inventory.Surface",
		"Knowledge.Concept",
		"Knowledge.Mined",
		"Lifecycle.Event",
		"Lifecycle.StateFamily",
		"Lifecycle.Terminal",
		"Projection.Column",
		"Projection.Consumer",
		"Projection.Filter",
		"Projection.Index",
		"Projection.Listener",
		"Projection.Requirement",
		"Projection.Subscription",
		"Projection.View",
		"Upstream.Constant",
		"Upstream.EffectClaim",
		"Upstream.FactScan",
		"Upstream.FactSnapshot",
		"Upstream.LifecyclePhase",
		"Upstream.PromptLocation",
		"Upstream.VSCodeAPI",
		"Upstream.VSCodeDTS",
		"Upstream.VSCodeDTSSurface",
	] {
		let Selector = format!("Target/Knowledge.redb#{Name}");

		let Row = ::Generator::Provenance::Digest::Declared::Input::Fn(&Root, &Selector);

		assert_eq!(Row.Kind, "File", "{Name} resolves to its typed table");

		assert_eq!(Row.SHA256.len(), 64, "{Name} has a real table digest");
	}

	Assert_Table_Selector_Changes(&Root, "Contract.Command", || {
		Store::Contract::Command::Write(
			&Store_Path,
			&[Store::Contract::Command::Type {
				ID: String::from("test.command.changed"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change command table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Service", || {
		Store::Contract::Service::Write(
			&Store_Path,
			&[Store::Contract::Service::Type {
				ID: String::from("testService"),

				Symbol: String::from("ITestService"),

				Type: String::from("ITestService"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Dependents: 1,

				Resolution: Store::Contract::Service::Resolution {
					Mechanism: String::from("createDecorator"),

					Module: String::from("vs/test.ts"),

					Key: String::from("ID"),

					Evidence: String::from("test"),
				},

				Derivation: String::from("test"),
			}],
		)
		.expect("change service table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Schema", || {
		Store::Contract::Schema::Write(
			&Store_Path,
			&[Store::Contract::Schema::Type {
				ID: String::from("vs/test.ts#ITest"),

				Kind: String::from("interface"),

				Name: String::from("ITest"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Extends: Vec::new(),

				Members: Vec::new(),

				Holes: Vec::new(),

				Derivation: String::from("test"),
			}],
		)
		.expect("change schema table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Channel", || {
		Store::Contract::Channel::Write(
			&Store_Path,
			&[Store::Contract::Channel::Type {
				ID: String::from("testChannel"),

				Target: String::from("handler"),

				Service: String::from("testService"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change channel table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Proxy", || {
		Store::Contract::Proxy::Write(
			&Store_Path,
			&[Store::Contract::Proxy::Type {
				ID: String::from("MainThreadTest"),

				Interface: String::from("MainThreadTestShape"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),

				SourceSHA256: None,

				Side: String::from("browser"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change proxy table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Route", || {
		Store::Contract::Route::Write(
			&Store_Path,
			&[Store::Contract::Route::Type {
				Command: String::from("test.command"),

				Handler: String::from("TestHandler"),

				Owner: String::from("Mountain"),

				Capability: String::new(),

				State: String::from("Routed"),
			}],
		)
		.expect("change route table");
	});

	Assert_Table_Selector_Changes(&Root, "Contract.Selection", || {
		Store::Contract::Selection::Write(
			&Store_Path,
			&[Store::Contract::Selection::Type {
				ID: String::from("Active"),

				Composition: String::from("Full"),

				Host: String::from("Mountain"),
			}],
		)
		.expect("change selection table");
	});

	Assert_Table_Selector_Changes(&Root, "Inventory.Menu", || {
		Store::Inventory::Menu::Write(
			&Store_Path,
			&[Store::Inventory::Menu::Type {
				Command: String::from("test.command"),

				Group: String::from("navigation"),

				When: String::new(),

				Module: String::from("vs/test.ts"),

				Line: Some(1),
			}],
		)
		.expect("change menu table");
	});

	Assert_Table_Selector_Changes(&Root, "Inventory.Keybinding", || {
		Store::Inventory::Keybinding::Write(
			&Store_Path,
			&[Store::Inventory::Keybinding::Type {
				Command: String::from("test.command"),

				Key: String::from("ctrl+k"),

				When: String::new(),

				Platform: String::from("win"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),
			}],
		)
		.expect("change keybinding table");
	});

	Assert_Table_Selector_Changes(&Root, "Inventory.Surface", || {
		Store::Inventory::Surface::Write(
			&Store_Path,
			&[Store::Inventory::Surface::Type {
				ID: String::from(
					"RendererMain/channel-registration/testChannel",
				),

				Plane: String::from("RendererMain"),

				Mechanism: String::from("channel-registration"),

				Key: String::from("testChannel"),

				Method: String::new(),

				Signature: String::new(),

				Owner: String::from("Common"),

				Provider: String::from("Native"),

				Source: String::from("vs/test.ts:1"),

				Status: String::from("Derived"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change surface table");
	});

	Assert_Table_Selector_Changes(&Root, "Lifecycle.Event", || {
		Store::Lifecycle::Event::Write(
			&Store_Path,
			&[Store::Lifecycle::Event::Type {
				Service: String::from("ITestService"),

				Name: String::from("onDidTest"),

				Signature: String::from("(e: TestEvent) => void"),

				Module: String::from("vs/test.ts"),

				Line: 1,
			}],
		)
		.expect("change event table");
	});

	Assert_Table_Selector_Changes(&Root, "Interface.ExtensionPoint", || {
		Store::Interface::ExtensionPoint::Write(
			&Store_Path,
			&[Store::Interface::ExtensionPoint::Type {
				ID: String::from("test.point"),

				Owner: String::from("Common"),

				Module: String::from("vs/test.ts"),

				Line: Some(1),
			}],
		)
		.expect("change extension point table");
	});

	Assert_Table_Selector_Changes(&Root, "Projection.Consumer", || {
		Store::Projection::Consumer::Write(
			&Store_Path,
			&[Store::Projection::Consumer::Type {
				Service: String::from("testService@vs/test.ts"),

				Symbol: String::from("ITestService"),

				Module: String::from("vs/consumer.ts"),

				Context: String::from("browser"),
			}],
		)
		.expect("change consumer table");
	});

	Assert_Table_Selector_Changes(&Root, "Build.Plan.Editor", || {
		Store::Build::Plan::Write(
			&Store_Path,
			&[Store::Build::Plan::Type {
				ID: String::from("Editor"),

				Schema: String::from("Land.BehaviouralIR/0"),

				Revision: String::from("test"),

				Text: String::from("{}"),

				Digest: String::from("0"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change editor plan row");
	});

	let Editor_Before = ::Generator::Provenance::Digest::Declared::Input::Fn(
		&Root,
		"Target/Knowledge.redb#Build.Plan.Editor",
	)
	.SHA256;

	Store::Build::Plan::Write(
		&Store_Path,
		&[
			Store::Build::Plan::Type {
				ID: String::from("Editor"),

				Schema: String::from("Land.BehaviouralIR/0"),

				Revision: String::from("test"),

				Text: String::from("{}"),

				Digest: String::from("0"),

				Derivation: String::from("test"),
			},
			Store::Build::Plan::Type {
				ID: String::from("Other"),

				Schema: String::from("Land.BehaviouralIR/0"),

				Revision: String::from("test"),

				Text: String::from("{}"),

				Digest: String::from("0"),

				Derivation: String::from("test"),
			},
		],
	)
	.expect("write another plan row");

	assert_eq!(
		Editor_Before,
		::Generator::Provenance::Digest::Declared::Input::Fn(
			&Root,
			"Target/Knowledge.redb#Build.Plan.Editor"
		)
		.SHA256,
		"another plan row leaves Build.Plan.Editor unchanged"
	);

	Assert_Table_Selector_Changes(&Root, "Upstream.Constant", || {
		Store::Upstream::Constant::Write(
			&Store_Path,
			&[Store::Upstream::Constant::Type {
				Name: String::from("TEST_CONSTANT"),

				Value: String::from("1"),

				Family: String::from("test.ts"),

				Origin: String::from("vs/test.ts:1"),
			}],
		)
		.expect("change constant table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.EffectClaim", || {
		Store::Upstream::EffectClaim::Write(
			&Store_Path,
			&[Store::Upstream::EffectClaim::Type {
				Domain: String::from("test"),

				Method: String::from("run"),

				Kind: String::from("Exact"),

				Known: true,
			}],
		)
		.expect("change effect claim table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.FactScan", || {
		Store::Upstream::FactScan::Write(
			&Store_Path,
			&[Store::Upstream::FactScan::Type {
				Key: String::from("Rest.Fact"),

				Matched: Vec::new(),

				Scanned: 1,

				Skipped: 0,
			}],
		)
		.expect("change fact scan table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.FactSnapshot", || {
		Store::Upstream::FactSnapshot::Write(
			&Store_Path,
			&[Store::Upstream::FactSnapshot::Type {
				Key: String::from("Rest.Fact"),

				Schema: String::from("land.fact-snapshot/1"),

				Generator: String::from("Rest Fact"),

				Version: String::from("1"),

				UpstreamRoot: String::from(
					"Dependency/Microsoft/Dependency/Editor",
				),

				UpstreamVersion: String::new(),

				UpstreamCommit: String::from("test"),

				UpstreamDigest: String::new(),

				Scanned: 1,

				Skipped: 0,

				Tables: BBTreeMap::new(),

				Inputs: BBTreeMap::new(),
			}],
		)
		.expect("change fact snapshot table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.LifecyclePhase", || {
		Store::Upstream::LifecyclePhase::Write(
			&Store_Path,
			&[Store::Upstream::LifecyclePhase::Type {
				Name: String::from("Starting"),

				Value: 1,

				Origin: String::from("vs/lifecycle.ts:1"),
			}],
		)
		.expect("change lifecycle phase table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.PromptLocation", || {
		Store::Upstream::PromptLocation::Write(
			&Store_Path,
			&[Store::Upstream::PromptLocation::Type {
				Family: String::from("Folder"),

				Name: String::from("Folder"),

				Path: String::from("~/prompts"),

				Source: String::new(),

				Storage: String::new(),

				Origin: String::from("vs/test.ts:1"),
			}],
		)
		.expect("change prompt location table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeAPI", || {
		Store::Upstream::VSCodeAPI::Write(
			&Store_Path,
			&[Store::Upstream::VSCodeAPI::Type {
				ID: String::from("RendererExtHost/vscode-api/test"),

				Plane: String::from("RendererExtHost"),

				Mechanism: String::from("vscode-api"),

				Key: String::from("test.run"),

				Method: String::from("run"),

				Signature: String::from("() => void"),

				Owner: String::from("Common"),

				Provider: String::from("Native"),

				Source: String::from("vs/test.d.ts:1"),

				Status: String::from("Derived"),

				Derivation: String::from("test"),
			}],
		)
		.expect("change vscode API table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeDTS", || {
		Store::Upstream::VSCodeDTS::Write(
			&Store_Path,
			&[Store::Upstream::VSCodeDTS::Type {
				Key: String::from("vscode-dts"),

				Namespaces: 1,

				Declarations: 1,

				Members: 1,
			}],
		)
		.expect("change vscode dts table");
	});

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeDTSSurface", || {
		Store::Upstream::VSCodeDTSSurface::Write(
			&Store_Path,
			&[Store::Upstream::VSCodeDTSSurface::Type {
				Index: 0,

				Namespace: String::from("vscode"),

				Name: String::from("test"),

				Kind: String::from("function"),

				Documentation: String::new(),
			}],
		)
		.expect("change vscode dts surface table");
	});

	Store::Upstream::VSCodeSchemaMeta::Write(
		&Store_Path,
		&[Store::Upstream::VSCodeSchemaMeta::Type {
			Key: String::from("schema"),

			Interfaces: 0,

			Methods: 0,

			API: 0,

			Types: 0,
		}],
	)
	.expect("seed vscode schema meta row");

	Assert_Table_Selector_Changes(&Root, "Upstream.VSCodeSchema", || {
		Store::Upstream::VSCodeSchemaAPI::Write(
			&Store_Path,
			&[Store::Upstream::VSCodeSchemaAPI::Type {
				Index: 0,

				Namespace: String::from("vscode"),

				Name: String::from("test"),

				Params: Vec::new(),

				Returns: String::from("void"),
			}],
		)
		.expect("change vscode schema API table");
	});

	let _ = std::fs::remove_dir_all(&Root);
}

use bbtree::unsync::BBTreeMap;

use crate::Support::Ledger::Assert_Table_Selector_Changes::Fn as Assert_Table_Selector_Changes;
use crate::Support::Ledger::Scratch::Fn as Scratch;
