//! # Test::Codegen::TransportManifest::Coverage::Policy_Rows_Covered: SurfaceDescriptor policy rows match their owners

/// The SurfaceDescriptor projection carries every SwallowPolicy, SkyEvent and
/// DisablePolicy row with the fields consumers read, derives every
/// NoRendererSink row from `Common::Surface::Policy::NoSink_Routes`, and
/// classifies each `Surface` family row by effective provider (Discard is an
/// explicit typed Disabled decision, Native is native glue, Relay is the
/// shared-owner bridge, Passthrough is stock or explicit override); counts come
/// from the owning Common tables, never hand literals.
#[test]
fn Policy_Rows_Covered() {

	let Rows = crate::Support::DescriptorRows::Fn();

	let Swallow:Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "SwallowPolicy")
		.collect();

	let mut Expected_Swallow:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for &(Pattern, Kind, Owner) in Common::IPC::Channel::Route::Swallow {
		let Action = match Kind {
			"Discard" => "DISCARD",

			"Native" => "SWALLOW",

			Other => Other,
		};

		Expected_Swallow.insert(format!("{Pattern}|{Action}:{Owner}"));
	}

	let Actual_Swallow:bbtree::unsync::BBTreeSet<String> = Swallow
		.iter()
		.map(|Row| format!("{}|{}", Row.Body.Member, Row.Body.Guard))
		.collect();

	assert_eq!(
		Swallow.len(),

		Common::IPC::Channel::Route::Swallow.len(),

		"one SwallowPolicy descriptor row per Common Route::Swallow declaration"
	);

	crate::Support::Coverage::Fn(
		&Expected_Swallow,

		&Actual_Swallow,

		"SwallowPolicy descriptor rows",
	)
	.expect("SwallowPolicy rows match Common Route::Swallow");

	for Row in &Swallow {
		assert_eq!(Row.Body.Shape, "Swallow", "SwallowPolicy shape");

		assert_eq!(Row.Body.EffectPolicy, "SwallowPolicy", "SwallowPolicy family field");

		assert!(
			Row.Body.TypeSignature.starts_with(&format!("Swallow<{}>:", Row.Body.Member)),

			"SwallowPolicy type signature names its pattern and kind"
		);
	}

	let SkyEvent:Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "SkyEvent")
		.collect();

	let Expected_Sky:bbtree::unsync::BBTreeSet<String> = Common::IPC::SkyEvent::Enum::All()
		.iter()
		.map(|Variant| Variant.AsStr().to_string())
		.collect();

	let Actual_Sky:bbtree::unsync::BBTreeSet<String> = SkyEvent
		.iter()
		.map(|Row| Row.Body.Member.clone())
		.collect();

	assert_eq!(
		SkyEvent.len(),

		Common::IPC::SkyEvent::Enum::All().len(),

		"one SkyEvent descriptor row per Common Sky event wire"
	);

	crate::Support::Coverage::Fn(&Expected_Sky, &Actual_Sky, "SkyEvent descriptor rows")
		.expect("SkyEvent rows match Common SkyEvent wires");

	for Row in &SkyEvent {
		assert_eq!(Row.Body.Shape, "SkyEvent", "SkyEvent shape");

		assert_eq!(Row.Body.Pattern, Common::Surface::Pattern::Enum::Event, "SkyEvent pattern");

		assert_eq!(Row.Body.TypeSignature, format!("SkyEvent<{}>", Row.Body.Member));
	}

	let Disable:Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "DisablePolicy")
		.collect();

	let Witness:Vec<&Common::Notice::SurfaceDescriptor> = Disable
		.iter()
		.copied()
		.filter(|Row| Row.Body.Shape == "DisableWitness")
		.collect();

	let Retained:Vec<&Common::Notice::SurfaceDescriptor> = Disable
		.iter()
		.copied()
		.filter(|Row| Row.Body.Shape == "DisableRetained")
		.collect();

	assert_eq!(
		Witness.len(),

		Common::Disable::Policy::Witness.len(),

		"one DisableWitness descriptor row per Common Disable Policy witness"
	);

	assert_eq!(
		Retained.len(),

		Common::Disable::Policy::Retained.len(),

		"one DisableRetained descriptor row per Common Disable Policy retained suffix"
	);

	assert_eq!(
		Disable.len(),

		Common::Disable::Policy::Witness.len()
			+ Common::Disable::Policy::Retained.len(),

		"one DisablePolicy descriptor row per disable decision"
	);

	for Row in &Disable {
		assert_eq!(
			Row.Body.Implementation,

			Common::Surface::State::Implementation::Enum::Disabled,

			"disable decisions are explicitly Disabled"
		);

		assert_eq!(
			Row.Body.State,

			Common::Surface::State::Lifecycle::Enum::Owned,

			"disable decisions are Owned"
		);

		assert_eq!(
			Row.Body.Verification,

			Common::Surface::State::Verification::Enum::None,

			"disable decisions are not Verified"
		);

		assert_eq!(Row.Body.Owner, "Rest", "disable decision owner");

		assert_eq!(Row.Body.Source, "Common::Disable::Policy", "disable decision source");
	}

	let Reverse:Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "Reverse")
		.collect();

	assert!(!Reverse.is_empty(), "Reverse descriptor rows are present");

	for Row in &Reverse {
		assert!(
			Row.Body.Handle != "None" && !Row.Body.Handle.is_empty(),

			"Reverse descriptor row carries the proxy ID in Handle"
		);

		assert!(
			!Row.Body.Key.is_empty(),

			"Reverse descriptor row carries the proxy interface in Key"
		);
	}

	let NoSink:Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "NoRendererSink")
		.collect();

	let Expected_NoSink:Vec<String> = Common::Surface::Policy::NoSink_Routes()
		.iter()
		.map(|Row| format!("NoRendererSink:{}", Row.Route))
		.collect();

	assert_eq!(
		NoSink.len(),

		Expected_NoSink.len(),

		"one NoRendererSink descriptor row per typed no-sink route policy row"
	);

	for Row in &NoSink {
		assert_eq!(Row.Body.Shape, "Capability", "no-sink policy row shape");

		assert_eq!(
			Row.Body.Kind,

			Common::Surface::Kind::Enum::WorkbenchService,

			"no-sink policy row kind"
		);

		assert_eq!(
			Row.Body.Pattern,

			Common::Surface::Pattern::Enum::Command,

			"no-sink policy row pattern"
		);

		assert_eq!(
			Row.Body.ReplyPolicy, "RefuseNoRenderer",

			"no-sink policy row carries the typed refusal reply policy"
		);

		assert_eq!(
			Row.Body.Implementation,

			Common::Surface::State::Implementation::Enum::Disabled,

			"no-sink policy row is an explicit Disabled decision"
		);

		assert_eq!(
			Row.Body.State,

			Common::Surface::State::Lifecycle::Enum::Owned,

			"no-sink policy row is Owned"
		);

		assert_eq!(
			Row.Body.Verification,

			Common::Surface::State::Verification::Enum::None,

			"no-sink policy row is not Verified"
		);

		assert_eq!(Row.Body.EffectPolicy, "Disabled", "no-sink effect policy");

		assert_eq!(
			Row.Body.Source,

			"Common::Surface::Policy::NoSink_Routes",

			"no-sink policy row source"
		);

		assert!(
			Expected_NoSink.contains(&Row.Body.Member),

			"no-sink policy row `{}` derives from Common::Surface::Policy",

			Row.Body.Member
		);
	}

	let Surfaces:Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "Surface")
		.collect();

	assert!(!Surfaces.is_empty(), "Surface descriptor rows are present");

	for Row in &Surfaces {
		assert!(
			Row.Body.Tile.starts_with("Mountain/"),

			"Surface row `{}` names its Mountain tile id",

			Row.Body.Member
		);

		match Row.Body.Provider.as_str() {
			"Discard" => {
				assert_eq!(
					Row.Body.Implementation,

					Common::Surface::State::Implementation::Enum::Disabled,

					"Discard provider `{}` is an explicit typed Disabled decision",

					Row.Body.Member
				);

				assert_eq!(
					Row.Body.State,

					Common::Surface::State::Lifecycle::Enum::Owned,

					"Discard provider `{}` stays Owned",

					Row.Body.Member
				);

				assert_eq!(
					Row.Body.Verification,

					Common::Surface::State::Verification::Enum::None,

					"Discard provider `{}` is unverified",

					Row.Body.Member
				);

				assert_eq!(
					Row.Body.EffectPolicy, "Disabled",

					"Discard provider `{}` carries the disable effect policy",

					Row.Body.Member
				);

				assert_eq!(
					Row.Body.RowState, "Override",

					"Discard provider `{}` is an authored override",

					Row.Body.Member
				);
			}

			"Native" => {
				assert_eq!(
					Row.Body.Implementation,

					Common::Surface::State::Implementation::Enum::Native,

					"Native provider `{}` is native glue",

					Row.Body.Member
				);

				assert_eq!(
					Row.Body.RowState, "Override",

					"Native provider `{}` is an authored override",

					Row.Body.Member
				);
			}

			"Relay" => {
				assert_eq!(
					Row.Body.Implementation,

					Common::Surface::State::Implementation::Enum::Bridge,

					"Relay provider `{}` is the shared-owner bridge",

					Row.Body.Member
				);

				assert_eq!(
					Row.Body.RowState, "Override",

					"Relay provider `{}` is an authored override",

					Row.Body.Member
				);
			}

			"Passthrough" => {
				assert!(
					Row.Body.RowState == "ProductTile" || Row.Body.RowState == "Override",

					"Passthrough provider `{}` is generated stock or an explicit override",

					Row.Body.Member
				);
			}

			Other => panic!(
				"Surface row `{}` carries unexpected provider `{Other}`",

				Row.Body.Member
			),
		}
	}

	for Provider in ["Discard", "Native", "Relay"] {
		assert!(
			Surfaces
				.iter()
				.any(|Row| Row.Body.Provider.as_str() == Provider),

			"Surface rows carry the `{Provider}` provider family"
		);
	}

	let MainThread:Vec<&Common::Notice::SurfaceDescriptor> = Rows
		.iter()
		.filter(|Row| Row.Body.Family == "MainThreadProtocol")
		.collect();

	for Row in &MainThread {
		assert!(
			matches!(Row.Body.ReplyPolicy.as_str(), "RefuseNoRenderer" | "NoReply"),

			"MainThreadProtocol row `{}` carries the typed reply policy",

			Row.Body.Member
		);
	}
}
