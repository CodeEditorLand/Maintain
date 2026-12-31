//! # Test::Codegen::TransportManifest::Coverage::Policy_Rows_Covered: SurfaceDescriptor policy rows match their owners

/// The SurfaceDescriptor projection carries every SwallowPolicy, SkyEvent and
/// DisablePolicy row with the fields consumers read; counts come from the
/// owning Common tables, never hand literals.
#[test]
fn Fn() {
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
}
