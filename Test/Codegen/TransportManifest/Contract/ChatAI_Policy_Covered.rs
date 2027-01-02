//! # Test::Codegen::TransportManifest::Contract::ChatAI_Policy_Covered: chat/LM capability rows are stock capabilities, agent-host disabled rows derive from the channel table, and no settings-policy row is emitted

/// Chat/LM capability rows exist for every upstream `vscode.d.ts` namespace and
/// are stock capabilities (never `DisabledCapability`); the only disabled
/// capability is the agent-host row derived from the stock channel table's
/// `AgentHostAbsent` rows; no SettingsPolicy row is emitted because Mountain
/// injects neither the AI-disable nor the workspace-trust setting.
#[test]
fn ChatAI_Policy_Covered() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows =
		::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		)
		.expect("surface descriptors derive");

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Dts_Rows = Store::Upstream::VSCodeDTSSurface::Read(&Store_Path)
		.expect("vscode.d.ts rows");

	let Chat_Rows: Vec<&Common::Notice::SurfaceDescriptor> =
		Rows.iter().filter(|Row| Row.Body.Family == "Capability").collect();

	let Expected: Vec<&str> = [("chat", "Chat"), ("lm", "LanguageModel")]
		.iter()
		.filter(|(Namespace, _)| {
			Dts_Rows.iter().any(|Row| Row.Namespace == *Namespace)
		})
		.map(|(_, Capability)| *Capability)
		.collect();

	assert_eq!(
		Chat_Rows.len(),
		Expected.len(),
		"chat and language-model capability rows match upstream vscode.d.ts namespaces"
	);

	for Row in &Chat_Rows {
		assert_eq!(
			Row.Body.Kind,
			Common::Surface::Kind::Enum::WorkbenchService
		);

		assert_eq!(Row.Body.Pattern, Common::Surface::Pattern::Enum::LocalOnly);

		assert_eq!(
			Row.Body.Implementation,
			Common::Surface::State::Implementation::Enum::Stock
		);

		assert_eq!(
			Row.Body.Verification,
			Common::Surface::State::Verification::Enum::Static
		);

		assert_eq!(Row.Body.Owner, "StockRenderer");

		assert_eq!(Row.Body.EffectPolicy, "None");

		assert!(Expected.contains(&Row.Body.Member.as_str()));

		assert!(Row.Body.TypeSignature.contains("StockCapability"));

		assert!(Row.Body.Source.contains("Store::Upstream::VSCodeDTSSurface"));
	}

	let Agent_Host_Channels = Common::IPC::Channel::Route::StockChannel
		.iter()
		.filter(|Row| Row.1 == "AgentHostAbsent")
		.count();

	let Disabled_Rows: Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "DisabledCapability")
		.collect();

	assert_eq!(
		Disabled_Rows.len(),
		usize::from(Agent_Host_Channels > 0),
		"the only disabled capability row is the derived agent-host row"
	);

	for Row in &Disabled_Rows {
		assert_eq!(Row.Body.Member, "AgentHost");

		assert_eq!(
			Row.Body.Implementation,
			Common::Surface::State::Implementation::Enum::Disabled
		);

		assert_eq!(
			Row.Body.Verification,
			Common::Surface::State::Verification::Enum::None
		);

		assert_eq!(Row.Body.Owner, "None");

		assert!(
			Row.Body.TypeSignature.contains("DisabledCapability<AgentHost>")
		);

		assert!(
			Row.Body
				.Source
				.contains("Common::IPC::Channel::Route::StockChannel")
		);
	}

	assert!(
		!Chat_Rows.iter().any(|Row| Row.Body.Member == "AgentHost"),
		"the agent-host capability is not a stock chat row"
	);

	let Policy_Rows: Vec<&Common::Notice::SurfaceDescriptor> =
		Rows.iter().filter(|Row| Row.Body.Family == "SettingsPolicy").collect();

	assert!(
		Policy_Rows.is_empty(),
		"no SettingsPolicy rows: Mountain injects no AI-disable or workspace-trust setting"
	);
}
