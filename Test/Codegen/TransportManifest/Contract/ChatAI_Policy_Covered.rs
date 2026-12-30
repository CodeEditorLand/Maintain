//! # Test::Codegen::TransportManifest::Contract::ChatAI_Policy_Covered: chat/LM disabled capability and settings-policy descriptors derive from upstream facts

/// Chat/LM disabled capability rows exist iff the product declares no
/// `defaultChatAgent` and upstream `vscode.d.ts` carries the namespace;
/// settings-policy rows resolve their keys from upstream configuration symbols.
#[test]
fn Fn() {
	let Model = crate::Support::Model::Fn();

	let Root = crate::Support::Root::Fn();

	let Rows = ::DeriveTransport::Transport::Project::SurfaceDescriptor::Fn(&Model, &Root)
		.expect("surface descriptors derive");

	let Product_Text =
		Hosted::Scan::File::Text(&Root.join("Element/Sky/Public/product.json"))
			.expect("product.json");

	let Product:serde_json::Value =
		serde_json::from_str(&Product_Text).expect("product.json parses");

	let Declared_Default_Chat_Agent = Product
		.get("defaultChatAgent")
		.map(|Value| !Value.is_null())
		.unwrap_or(false);

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Dts_Rows =
		Store::Upstream::VSCodeDTSSurface::Read(&Store_Path).expect("vscode.d.ts rows");

	let Capability_Rows:Vec<&Common::Surface::Descriptor::Struct> = Rows
		.iter()
		.filter(|Row| Row.Family == "DisabledCapability")
		.collect();

	let Expected:Vec<&str> = match Declared_Default_Chat_Agent {
		true => Vec::new(),

		false => [("chat", "Chat"), ("lm", "LanguageModel")]
			.iter()
			.filter(|(Namespace, _)| {
				Dts_Rows.iter().any(|Row| Row.Namespace == *Namespace)
			})
			.map(|(_, Capability)| *Capability)
			.collect(),
	};

	assert_eq!(
		Capability_Rows.len(),
		Expected.len(),
		"disabled capability rows match product.json + upstream vscode.d.ts namespaces"
	);

	for Row in &Capability_Rows {
		assert_eq!(Row.Kind, Common::Surface::Kind::Enum::WorkbenchService);

		assert_eq!(Row.Pattern, Common::Surface::Pattern::Enum::LocalOnly);

		assert_eq!(
			Row.Implementation,
			Common::Surface::State::Implementation::Enum::Disabled
		);

		assert_eq!(
			Row.Verification,
			Common::Surface::State::Verification::Enum::None
		);

		assert_eq!(Row.Owner, "StockRenderer");

		assert_eq!(Row.Codec, "None");

		assert_eq!(Row.ReplyPolicy, "None");

		assert!(Expected.contains(&Row.Member.as_str()));

		assert!(Row.Source.contains("Element/Sky/Public/product.json"));
	}

	let Configuration_Keys = Store::Upstream::ContributionConfigurationKey::Read(&Store_Path)
		.expect("configuration key rows");

	let Policy_Rows:Vec<&Common::Surface::Descriptor::Struct> = Rows
		.iter()
		.filter(|Row| Row.Family == "SettingsPolicy")
		.collect();

	let Resolved:Vec<(&str, String)> = ["ChatAIDisabledSettingId", "WORKSPACE_TRUST_ENABLED"]
		.iter()
		.filter_map(|Symbol| {
			Configuration_Keys
				.iter()
				.find(|Row| Row.Symbol == *Symbol)
				.map(|Row| (*Symbol, Row.Key.clone()))
		})
		.collect();

	assert_eq!(
		Policy_Rows.len(),
		Resolved.len(),
		"settings-policy rows match resolved upstream configuration symbols"
	);

	for Row in &Policy_Rows {
		let (_, Key) = Resolved
			.iter()
			.find(|(Symbol, _)| Row.Member == *Symbol)
			.expect("resolved upstream symbol");

		assert!(Row.Source.contains(Key.as_str()));

		assert!(Row.TypeSignature.contains(Key.as_str()));

		assert_eq!(
			Row.Implementation,
			Common::Surface::State::Implementation::Enum::Native
		);

		assert_eq!(Row.Owner, "Mountain");

		assert_eq!(Row.Codec, "Hosted::Persistence");

		assert_eq!(Row.Kind, Common::Surface::Kind::Enum::State);

		assert_eq!(Row.Pattern, Common::Surface::Pattern::Enum::StateSnapshot);
	}
}