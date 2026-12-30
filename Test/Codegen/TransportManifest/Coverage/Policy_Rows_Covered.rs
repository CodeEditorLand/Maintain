//! # Test::Codegen::TransportManifest::Coverage::Policy_Rows_Covered: SurfaceDescriptor policy rows match their owners

/// The SurfaceDescriptor projection carries every SwallowPolicy, SkyEvent and
/// DisablePolicy row with the fields consumers read; counts come from the
/// owning Common tables, never hand literals.
#[test]
fn Fn() {
	let Rows = crate::Support::DescriptorRows::Fn();

	let Swallow:Vec<&Common::Surface::Descriptor::Struct> = Rows
		.iter()
		.filter(|Row| Row.Family == "SwallowPolicy")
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
		.map(|Row| format!("{}|{}", Row.Member, Row.Guard))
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
		assert_eq!(Row.Shape, "Swallow", "SwallowPolicy shape");
		assert_eq!(Row.EffectPolicy, "SwallowPolicy", "SwallowPolicy family field");
		assert!(
			Row.TypeSignature.starts_with(&format!("Swallow<{}>:", Row.Member)),
			"SwallowPolicy type signature names its pattern and kind"
		);
	}

	let SkyEvent:Vec<&Common::Surface::Descriptor::Struct> = Rows
		.iter()
		.filter(|Row| Row.Family == "SkyEvent")
		.collect();

	let Expected_Sky:bbtree::unsync::BBTreeSet<String> = Common::IPC::SkyEvent::Enum::All()
		.iter()
		.map(|Variant| Variant.AsStr().to_string())
		.collect();

	let Actual_Sky:bbtree::unsync::BBTreeSet<String> = SkyEvent
		.iter()
		.map(|Row| Row.Member.clone())
		.collect();

	assert_eq!(
		SkyEvent.len(),
		Common::IPC::SkyEvent::Enum::All().len(),
		"one SkyEvent descriptor row per Common Sky event wire"
	);

	crate::Support::Coverage::Fn(&Expected_Sky, &Actual_Sky, "SkyEvent descriptor rows")
		.expect("SkyEvent rows match Common SkyEvent wires");

	for Row in &SkyEvent {
		assert_eq!(Row.Shape, "SkyEvent", "SkyEvent shape");
		assert_eq!(Row.Pattern, Common::Surface::Pattern::Enum::Event, "SkyEvent pattern");
		assert_eq!(Row.TypeSignature, format!("SkyEvent<{}>", Row.Member));
	}

	let Disable:Vec<&Common::Surface::Descriptor::Struct> = Rows
		.iter()
		.filter(|Row| Row.Family == "DisablePolicy")
		.collect();

	let Witness:Vec<&Common::Surface::Descriptor::Struct> = Disable
		.iter()
		.copied()
		.filter(|Row| Row.Shape == "DisableWitness")
		.collect();

	let Retained:Vec<&Common::Surface::Descriptor::Struct> = Disable
		.iter()
		.copied()
		.filter(|Row| Row.Shape == "DisableRetained")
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
			Row.Implementation,
			Common::Surface::State::Implementation::Enum::Disabled,
			"disable decisions are explicitly Disabled"
		);
		assert_eq!(
			Row.State,
			Common::Surface::State::Lifecycle::Enum::Owned,
			"disable decisions are Owned"
		);
		assert_eq!(
			Row.Verification,
			Common::Surface::State::Verification::Enum::None,
			"disable decisions are not Verified"
		);
		assert_eq!(Row.Owner, "Rest", "disable decision owner");
		assert_eq!(Row.Source, "Common::Disable::Policy", "disable decision source");
	}

	let Reverse:Vec<&Common::Surface::Descriptor::Struct> = Rows
		.iter()
		.filter(|Row| Row.Family == "Reverse")
		.collect();

	assert!(!Reverse.is_empty(), "Reverse descriptor rows are present");

	for Row in &Reverse {
		assert!(
			Row.Handle != "None" && !Row.Handle.is_empty(),
			"Reverse descriptor row carries the proxy ID in Handle"
		);
		assert!(
			!Row.Key.is_empty(),
			"Reverse descriptor row carries the proxy interface in Key"
		);
	}
}
