//! # Test::Boundary::Boundary::Codegen_Derive_Metadata_Stay_Canonical: Codegen, Derive and Generator leaf metadata stays canonical.

/// Codegen, Derive and Generator leaf docs, crate metadata, path literals,
/// renderer identities and GeneratorRegistry prose stay canonical.
#[test]
fn Codegen_Derive_Metadata_Stay_Canonical() {
	let Root = crate::Support::Land_Root::Fn();

	let Maintain = Root.join("Element/Maintain");

	let mut Stale: Vec<String> = Vec::new();

	for Entry in std::fs::read_dir(&Maintain).expect("read Maintain") {
		let Entry = Entry.expect("Maintain entry");

		let Name = Entry.file_name().to_string_lossy().into_owned();

		if !Name.starts_with("Codegen") && !Name.starts_with("Derive") {
			continue;
		}

		let Crate = Entry.path();

		for File in
			Files(&Crate, &["rs", "md", "ts", "tsx", "toml", "txt", "json"])
		{
			let Text =
				std::fs::read_to_string(&File).expect("read leaf metadata");

			let Relative = File
				.strip_prefix(&Root)
				.unwrap_or(&File)
				.to_string_lossy()
				.replace('\\', "/");

			let Rust =
				File.extension().and_then(|Each| Each.to_str()) == Some("rs");

			let Test_File = File
				.file_name()
				.and_then(|Each| Each.to_str())
				.is_some_and(|Each| Each == "Tests.rs" || Each == "Test.rs");

			let mut In_Test = false;

			for (Index, Line) in Text.lines().enumerate() {
				let Comment = Line.trim_start().starts_with("//");

				if Line.contains("#[cfg(test)]") {
					In_Test = true;
				}

				if Old_Codegen(Line) && (!Rust || Comment) {
					Stale.push(format!(
						"{Relative}:{}: old Codegen path `{}`",
						Index + 1,
						Line.trim()
					));
				}

				if Moved_Derive(Line) {
					Stale.push(format!(
						"{Relative}:{}: old Derive path `{}`",
						Index + 1,
						Line.trim()
					));
				}

				if Rust && !In_Test && !Test_File {
					for Literal in Path_Literals(Line) {
						if Name.starts_with("Derive")
							&& Legacy_Rest_Key(&Literal)
						{
							continue;
						}

						if !Root.join(&Literal).exists() {
							Stale.push(format!(
								"{Relative}: missing path literal `{Literal}`"
							));
						}
					}
				}
			}
		}
	}

	for Entry in std::fs::read_dir(&Maintain).expect("read Maintain") {
		let Entry = Entry.expect("Maintain entry");

		let Name = Entry.file_name().to_string_lossy().into_owned();

		if !Name.starts_with("Codegen")
			&& !Name.starts_with("Derive")
			&& Name != "Generator"
		{
			continue;
		}

		let Crate = Entry.path();

		let Manifest = Crate.join("Cargo.toml");

		if !Manifest.is_file() {
			Stale.push(format!("Element/Maintain/{Name}: missing Cargo.toml"));

			continue;
		}

		let Text =
			std::fs::read_to_string(&Manifest).expect("read crate manifest");

		if !Text.contains(&format!("name = \"{Name}\"")) {
			Stale.push(format!(
				"Element/Maintain/{Name}/Cargo.toml: package name does not match directory"
			));
		}

		if !Text.contains("path = \"Source/Library.rs\"") {
			Stale.push(format!(
				"Element/Maintain/{Name}/Cargo.toml: lib path is not Source/Library.rs"
			));
		}

		if !Crate.join("Source/Library.rs").is_file() {
			Stale.push(format!(
				"Element/Maintain/{Name}/Source/Library.rs: missing library source"
			));
		}
	}

	for File in Files(
		&Maintain.join("Generator"),
		&["rs", "md", "ts", "tsx", "toml", "txt", "json"],
	) {
		let Text =
			std::fs::read_to_string(&File).expect("read Generator metadata");

		let Relative = File
			.strip_prefix(&Root)
			.unwrap_or(&File)
			.to_string_lossy()
			.replace('\\', "/");

		let Rust =
			File.extension().and_then(|Each| Each.to_str()) == Some("rs");

		let Test_File = File
			.file_name()
			.and_then(|Each| Each.to_str())
			.is_some_and(|Each| Each == "Tests.rs" || Each == "Test.rs");

		let mut In_Test = false;

		for (Index, Line) in Text.lines().enumerate() {
			if Line.contains("#[cfg(test)]") {
				In_Test = true;
			}

			if Moved_Derive(Line) {
				Stale.push(format!(
					"{Relative}:{}: old Derive path `{}`",
					Index + 1,
					Line.trim()
				));
			}

			if Old_Codegen_Path(Line) {
				Stale.push(format!(
					"{Relative}:{}: old Codegen path `{}`",
					Index + 1,
					Line.trim()
				));
			}

			if Rust && !In_Test && !Test_File {
				for Literal in Path_Literals(Line) {
					if Literal.contains("/Target/") {
						continue;
					}

					if !Root.join(&Literal).exists() {
						Stale.push(format!(
							"{Relative}: missing path literal `{Literal}`"
						));
					}
				}
			}
		}
	}

	let Rest_Text = Files(
		&Maintain.join("DeriveImplementation/Source/Implementation/Path/Rest"),
		&["rs"],
	)
	.iter()
	.map(|Each| std::fs::read_to_string(Each).expect("read Rest path"))
	.collect::<Vec<String>>()
	.join("\n");

	for Key in Legacy_Rest {
		if !Rest_Text.contains(&format!("\"{Key}\"")) {
			Stale.push(format!(
				"Element/Maintain/DeriveImplementation/Source/Implementation/Path/Rest: legacy key `{Key}` is not declared"
			));
		}
	}

	for &(Crate, Needle) in Renderer_Identities {
		let Source = Files(&Maintain.join(Crate).join("Source"), &["rs"])
			.iter()
			.map(|Each| {
				std::fs::read_to_string(Each)
					.expect("read renderer identity owner")
			})
			.collect::<Vec<String>>()
			.join("\n");

		assert!(
			Source.contains(Needle),
			"{Crate} must preserve renderer identity `{Needle}`"
		);
	}

	let mut Identity_Crates: Vec<String> = Vec::new();

	for Entry in std::fs::read_dir(&Maintain).expect("read Maintain") {
		let Entry = Entry.expect("Maintain entry");

		let Name = Entry.file_name().to_string_lossy().into_owned();

		if !Name.starts_with("Codegen") {
			continue;
		}

		let mut Owns = false;

		for File in Files(&Entry.path().join("Source"), &["rs"]) {
			let Text =
				std::fs::read_to_string(&File).expect("read identity owner");

			for Line in Text.lines() {
				if Line.trim_start().starts_with("//") {
					continue;
				}

				if Line.contains("\"Codegen::")
					&& (Line.contains("/1\"")
						|| Line.contains("/2\"")
						|| Line.contains("\"Codegen::Engine::Contract\""))
				{
					Owns = true;
				}
			}
		}

		if Owns {
			Identity_Crates.push(Name);
		}
	}

	for Crate in &Identity_Crates {
		if !Renderer_Identities
			.iter()
			.any(|(Pinned, _)| *Pinned == Crate.as_str())
		{
			Stale.push(format!(
				"Element/Maintain/{Crate}/Source: renderer identity literals are not pinned by Renderer_Identities"
			));
		}
	}

	let GeneratorRegistry_Root = Maintain.join("GeneratorRegistry/Source");

	let mut GeneratorRegistry_Files: Vec<std::path::PathBuf> =
		Files(&GeneratorRegistry_Root, &["rs"]);

	GeneratorRegistry_Files.sort();

	let mut GeneratorRegistry_Sources: Vec<(String, String)> = Vec::new();

	for File in GeneratorRegistry_Files {
		let Text = std::fs::read_to_string(&File)
			.expect("read GeneratorRegistry source");

		let Relative = File
			.strip_prefix(&Maintain)
			.unwrap_or(&File)
			.to_string_lossy()
			.replace('\\', "/");

		GeneratorRegistry_Sources.push((Relative, Text));
	}

	assert!(
		GeneratorRegistry_Sources
			.iter()
			.any(|(Relative, _)| Relative.as_str()
				== "GeneratorRegistry/Source/Library.rs"),
		"GeneratorRegistry Source/Library.rs barrel must remain"
	);

	for (Relative, Text) in &GeneratorRegistry_Sources {
		for (Index, Line) in Text.lines().enumerate() {
			if Old_Codegen(Line) {
				Stale.push(format!(
					"Element/Maintain/{Relative}:{}: old Codegen prose `{}`",
					Index + 1,
					Line.trim()
				));
			}

			if Moved_Derive(Line) {
				Stale.push(format!(
					"Element/Maintain/{Relative}:{}: old Derive prose `{}`",
					Index + 1,
					Line.trim()
				));
			}
		}

		for Literal in Path_Literals(Text) {
			if Literal.contains("/Target/") {
				continue;
			}

			if !Root.join(&Literal).exists() {
				Stale.push(format!(
					"Element/Maintain/{Relative}: missing path literal `{Literal}`"
				));
			}
		}
	}

	let Registry: String = GeneratorRegistry_Sources
		.iter()
		.map(|(_, Text)| Text.as_str())
		.collect::<Vec<&str>>()
		.join("\n");

	let Lines: Vec<&str> = Registry.lines().collect();

	let mut At = 0usize;

	let mut Codegen_Rows = 0usize;

	let mut Generator_IDs: Vec<String> = Vec::new();

	let mut Generator_Owners: Vec<String> = Vec::new();

	while At < Lines.len() {
		if Lines[At].trim() == "Generator {" {
			let Start = At;

			At += 1;

			let mut ID = String::new();

			let mut Verb = String::new();

			let mut Regen = String::new();

			let mut Owner = String::new();

			let mut Producer = String::new();

			let mut Source = String::new();

			let mut Version = String::new();

			let mut Schema = String::new();

			let mut Certificate = String::new();

			while At < Lines.len() && Lines[At].trim() != "}," {
				let Trimmed = Lines[At].trim();

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "ID") {
					ID = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Verb") {
					Verb = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Regen") {
					Regen = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Owner") {
					Owner = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Producer") {
					Producer = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Source") {
					Source = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Version") {
					Version = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Schema") {
					Schema = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Certificate") {
					Certificate = Value;
				}

				At += 1;
			}

			if ID.is_empty()
				|| Owner.is_empty()
				|| Producer.is_empty()
				|| Source.is_empty()
				|| Regen.is_empty()
				|| Version.is_empty()
				|| Schema.is_empty()
				|| !Root.join(&Source).exists()
				|| (!Certificate.is_empty()
					&& !Root.join(&Certificate).exists())
				|| !Regen.starts_with("cargo run ")
			{
				Stale.push(format!(
					"Element/Maintain/GeneratorRegistry/Source:{}: generator `{ID}` has incomplete metadata (Owner=`{Owner}`, Producer=`{Producer}`, Source=`{Source}`, Regen=`{Regen}`, Version=`{Version}`, Schema=`{Schema}`, Certificate=`{Certificate}`)",

					Start + 1
				));
			}

			if !ID.is_empty()
				&& !Owner.is_empty()
				&& !ID.starts_with(&format!("{Owner}."))
			{
				Stale.push(format!(
					"Element/Maintain/GeneratorRegistry/Source:{}: generator `{ID}` ID does not start with Owner `{Owner}.`",

					Start + 1
				));
			}

			if ID.starts_with("Maintain.Codegen.") {
				Codegen_Rows += 1;

				let Expected =
					format!("cargo run -q -p Maintain -- Codegen {Verb}");

				if Verb.is_empty() || Regen != Expected {
					Stale.push(format!(
						"Element/Maintain/GeneratorRegistry/Source:{}: {ID} Regen `{Regen}` does not match verb `{Verb}`",

						Start + 1
					));
				}
			}

			Generator_IDs.push(ID);

			Generator_Owners.push(Owner);
		}

		At += 1;
	}

	let Generator_Duplicates = Duplicates(&Generator_IDs);

	if !Generator_Duplicates.is_empty() {
		Stale.push(format!(
			"Element/Maintain/GeneratorRegistry/Source: duplicate Generator IDs: {}",

			Generator_Duplicates.join(", ")
		));
	}

	if Codegen_Rows < 24 {
		Stale.push(format!(
			"Element/Maintain/GeneratorRegistry/Source: expected at least 24 Codegen generator rows, found {Codegen_Rows}"
		));
	}

	let mut Derivation_At = 0usize;

	let mut Codegen_Derivations = 0usize;

	let mut Derivation_IDs: Vec<String> = Vec::new();

	while Derivation_At < Lines.len() {
		if Lines[Derivation_At].trim() == "Derivation {" {
			let Start = Derivation_At;

			Derivation_At += 1;

			let mut Depth = 1usize;

			let mut ID = String::new();

			let mut Verb = String::new();

			let mut Section = String::new();

			let mut Ledger_Row = false;

			let mut Ledger_ID = String::new();

			let mut Domain = String::new();

			let mut Source = String::new();

			let mut Regen = String::new();

			let mut Certificate = String::new();

			while Derivation_At < Lines.len() && Depth > 0 {
				let Trimmed = Lines[Derivation_At].trim();

				if Trimmed.ends_with('{') {
					Depth += 1;
				}

				if Trimmed == "}," || Trimmed == "}" {
					Depth -= 1;
				}

				if Trimmed.contains("Ledger_Row {") {
					Ledger_Row = true;
				}

				if ID.is_empty() {
					if let Some(Value) = Quoted_Field_Spaced(Trimmed, "ID") {
						ID = Value;
					}
				} else if Ledger_ID.is_empty() {
					if let Some(Value) = Quoted_Field_Spaced(Trimmed, "ID") {
						Ledger_ID = Value;
					}
				}

				if Verb.is_empty() {
					if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Verb") {
						Verb = Value;
					}
				}

				if Section.is_empty() {
					if let Some(Rest) = Trimmed.strip_prefix("Section:") {
						Section = Rest
							.trim()
							.trim_start_matches("Section::")
							.trim_end_matches(',')
							.trim()
							.to_string();
					}
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Source") {
					Source = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Regen") {
					Regen = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Certificate") {
					Certificate = Value;
				}

				if let Some(Value) = Quoted_Field_Spaced(Trimmed, "Domain") {
					Domain = Value;
				}

				Derivation_At += 1;
			}

			if ID.is_empty() || Verb.is_empty() || Section.is_empty() {
				Stale.push(format!(
					"Element/Maintain/GeneratorRegistry/Source:{}: Derivation `{ID}` has incomplete metadata (Verb=`{Verb}`, Section=`{Section}`)",

					Start + 1
				));
			}

			if Ledger_Row
				&& (Source.is_empty()
					|| Regen.is_empty()
					|| !Root.join(&Source).exists())
			{
				Stale.push(format!(
					"Element/Maintain/GeneratorRegistry/Source:{}: Derivation `{ID}` ledger has incomplete Source/Regen (Source=`{Source}`, Regen=`{Regen}`)",

					Start + 1
				));
			}

			if Ledger_Row && (Ledger_ID.is_empty() || Domain.is_empty()) {
				Stale.push(format!(
					"Element/Maintain/GeneratorRegistry/Source:{}: Derivation `{ID}` ledger has incomplete metadata (Ledger ID=`{Ledger_ID}`, Domain=`{Domain}`)",

					Start + 1
				));
			}

			if !Certificate.is_empty() && !Root.join(&Certificate).exists() {
				Stale.push(format!(
					"Element/Maintain/GeneratorRegistry/Source:{}: Derivation `{ID}` Certificate path `{Certificate}` does not exist",

					Start + 1
				));
			}

			if ID.starts_with("Maintain.Codegen.")
				|| ID.starts_with("Maintain.Derive.")
			{
				Codegen_Derivations += 1;
			}

			Derivation_IDs.push(ID);
		}

		if !Lines
			.get(Derivation_At)
			.is_some_and(|Line| Line.trim() == "Derivation {")
		{
			Derivation_At += 1;
		}
	}

	let Derivation_Duplicates = Duplicates(&Derivation_IDs);

	if !Derivation_Duplicates.is_empty() {
		Stale.push(format!(
			"Element/Maintain/GeneratorRegistry/Source: duplicate Derivation IDs: {}",

			Derivation_Duplicates.join(", ")
		));
	}

	if Codegen_Derivations == 0 {
		Stale.push(String::from(
			"Element/Maintain/GeneratorRegistry/Source: expected at least 1 Codegen/Derive Derivation row"
		));
	}

	let mut Owner_At = 0usize;

	let mut Owner_Rows = 0usize;

	let mut Owner_Names: Vec<String> = Vec::new();

	while Owner_At < Lines.len() {
		if Lines[Owner_At].trim_start().starts_with("Owner {") {
			let Start = Owner_At;

			let mut Name = String::new();

			let mut Root_Path = String::new();

			let mut Provides = false;

			loop {
				let Line = Lines[Owner_At];

				if Name.is_empty() {
					if let Some(Value) = Quoted_Field_Spaced(Line, "Name") {
						Name = Value;
					}
				}

				if Root_Path.is_empty() {
					if let Some(Value) = Quoted_Field_Spaced(Line, "Root") {
						Root_Path = Value;
					}
				}

				let Compact = Line.replace(' ', "");

				if Compact.contains("Provides:&[")
					&& !Compact.contains("Provides:&[]")
				{
					Provides = true;
				}

				if Line.trim_end().ends_with("},")
					|| Line.trim_end().ends_with("}")
				{
					break;
				}

				Owner_At += 1;

				if Owner_At >= Lines.len() {
					break;
				}
			}

			Owner_Rows += 1;

			Owner_Names.push(Name.clone());

			if Name.is_empty()
				|| Root_Path.is_empty()
				|| !Root.join(&Root_Path).is_dir()
				|| !Provides
			{
				Stale.push(format!(
					"Element/Maintain/GeneratorRegistry/Source:{}: Owner row has incomplete metadata (Name=`{Name}`, Root=`{Root_Path}`, Provides={Provides})",

					Start + 1
				));
			}
		}

		Owner_At += 1;
	}

	if Owner_Rows < 3 {
		Stale.push(format!(
			"Element/Maintain/GeneratorRegistry/Source: expected at least 3 Owner rows, found {Owner_Rows}"
		));
	}

	let Owner_Duplicates = Duplicates(&Owner_Names);

	if !Owner_Duplicates.is_empty() {
		Stale.push(format!(
			"Element/Maintain/GeneratorRegistry/Source: duplicate Owner names: {}",

			Owner_Duplicates.join(", ")
		));
	}

	for Owner in &Generator_Owners {
		if !Owner_Names.contains(Owner) {
			Stale.push(format!(
				"Element/Maintain/GeneratorRegistry/Source: generator Owner `{Owner}` is not declared in Owners()"
			));
		}
	}

	assert!(
		Stale.is_empty(),
		"stale Codegen/Derive leaf metadata:\n{}",
		Stale.join("\n")
	);
}

#[test]
fn Negative_Controls() {
	assert!(Old_Codegen("//! `Codegen::Generator::DTO::Fn`"));

	assert!(Old_Codegen(
		"//! `Element/Maintain/CodegenOutput/Source/Output/Tier.rs`"
	));

	assert!(Old_Codegen("CodegenGenerator"));

	assert!(!Old_Codegen("//! `Generator::Codegen::Engine::Emit::Skip`"));

	assert!(!Old_Codegen("//! `CodegenIdentity::Identity::IdentityIdentity`"));

	assert!(Old_Codegen_Path(
		"//! `Element/Maintain/Codegen/Source/Output/Tier.rs`"
	));

	assert!(!Old_Codegen_Path("//! `Codegen::Engine::Emit::Skip`"));

	assert!(Moved_Derive("//! `Derive::Transport::Project`"));

	assert!(Moved_Derive("let X = \"Derive::DTO::Manifest\";"));

	assert!(!Moved_Derive("//! `DeriveTransport::Transport::Project`"));

	assert!(!Moved_Derive("//! `DeriveDTO::DTO::Derive::Surface::Fn`"));

	assert!(!Moved_Derive("//! `Derive::IPC::Project`"));

	assert!(Legacy_Rest_Key("Element/Rest/Generated/Fact/channels.json"));

	assert!(!Legacy_Rest_Key("Element/Rest/Generated/Fact/unknown.json"));

	assert_eq!(
		Quoted_Field(
			"Owner { Name:\"Maintain\", Root:\"Element/Maintain\" },",
			"Name:\""
		),
		Some(String::from("Maintain"))
	);

	assert!(Quoted_Field("Owner {", "Name:\"").is_none());

	assert_eq!(
		Quoted_Field_Spaced(
			"Owner { Name: \"Maintain\", Root: \"Element/Maintain\" },",
			"Name"
		),
		Some(String::from("Maintain"))
	);

	assert_eq!(
		Quoted_Field_Spaced("ID: \"Maintain.Functionality\",", "ID"),
		Some(String::from("Maintain.Functionality"))
	);

	assert!(Quoted_Field_Spaced("Ledger_ID: \"X\"", "ID").is_none());

	assert_eq!(
		Duplicates(&[String::from("A"), String::from("B"), String::from("A"),]),
		vec![String::from("A")]
	);

	let Literals = Path_Literals(
		"let A = \"Element/Common/Foo.rs\";\nlet B = \"Element/Common/{Name}.rs\";\n",
	);

	assert_eq!(Literals.len(), 1);

	assert_eq!(Literals[0], "Element/Common/Foo.rs");
}

/// The seven legacy Rest logical fact keys that are derivation identifiers, not
/// files.
const Legacy_Rest: &[&str] = &[
	"Element/Rest/Generated/Fact/channels.json",
	"Element/Rest/Generated/Fact/commands.json",
	"Element/Rest/Generated/Fact/events.json",
	"Element/Rest/Generated/Fact/proxies.json",
	"Element/Rest/Generated/Fact/schemas.json",
	"Element/Rest/Generated/Fact/services.json",
	"Element/Rest/Generated/Fact/surfaces.json",
];

/// Representative renderer identity literals, one per Codegen* crate that owns
/// any.
const Renderer_Identities: &[(&str, &str)] = &[
	("CodegenDTO", "Codegen::Contract::Render::Module/1"),
	(
		"CodegenDiagnosticRegistry",
		"Codegen::Generator::DiagnosticRegistry::RenderTypeScript/1",
	),
	("CodegenDirectoryFence", "Codegen::Generator::DirectoryFence::Render/1"),
	("CodegenEndpoint", "Codegen::Generator::Endpoint::RenderRust/1"),
	("CodegenEngine", "Codegen::Engine::Contract"),
	(
		"CodegenEnvironmentDescriptor",
		"Codegen::Generator::EnvironmentDescriptor::RenderTypeScript/1",
	),
	(
		"CodegenEnvironmentRegistry",
		"Codegen::Generator::EnvironmentRegistry::RenderRust/1",
	),
	(
		"CodegenIdentity",
		"Codegen::Generator::Identity::BuildInfo::RenderDocs/1",
	),
	(
		"CodegenLanguageFeatureSurface",
		"Codegen::Generator::LanguageFeatureSurface::Render::Map/2",
	),
	(
		"CodegenMainThreadProtocol",
		"Codegen::Generator::MainThreadProtocol::Render/2",
	),
	(
		"CodegenObjectOwnership",
		"Codegen::Generator::ObjectOwnership::RenderRust/1",
	),
	("CodegenPathLayout", "Codegen::Generator::PathLayout::RenderTypeScript/1"),
	("CodegenProduct", "Codegen::Product::Merge::Render/1"),
	("CodegenProtocol", "Codegen::Generator::Protocol::Render::MountainRPC/1"),
	("CodegenReverse", "Codegen::Generator::Reverse::Render/1"),
	("CodegenServices", "Codegen::Generator::Services::Registry::RenderRust/1"),
	(
		"CodegenSkyBridgeAdapters",
		"Codegen::Generator::SkyBridgeAdapters::Render/1",
	),
	(
		"CodegenTransport",
		"Codegen::Output::Transport::SurfaceDescriptor::RenderRust/1",
	),
	("CodegenSync", "Codegen::Sync::Registry::Channel::RenderCompact/1"),
	(
		"CodegenTerminalRegistry",
		"Codegen::Generator::TerminalRegistry::RenderRust/1",
	),
	("CodegenTier", "Codegen::Output::Tier::Render/1"),
	(
		"CodegenTransport",
		"Codegen::Output::Transport::SurfaceDescriptor::RenderRust/1",
	),
	(
		"CodegenURISchemeRegistry",
		"Codegen::Generator::URISchemeRegistry::RenderRust/1",
	),
	(
		"CodegenValueConverters",
		"Codegen::Generator::ValueConverters::RenderRust/1",
	),
];

/// Whether one literal is one of the seven legacy Rest logical fact keys.
fn Legacy_Rest_Key(Literal: &str) -> bool { Legacy_Rest.contains(&Literal) }

/// Whether one line names a retired Codegen crate path or old generator symbol.
fn Old_Codegen(Line: &str) -> bool {
	let Cleaned = Line.replace("Generator::Codegen::", "VALID::");

	for Needle in [
		"Codegen::Generator",
		"Codegen::Product",
		"Codegen::Sync",
		"Codegen::Engine",
		"Codegen::Output",
		"Codegen::Contract",
		"Codegen::Derivation",
		"Codegen::Identity",
		"CodegenGenerator",
		"Element/Maintain/Codegen/Source",
		"Element/Maintain/CodegenContract/Source/Generator/",
		"Element/Maintain/CodegenContract/Source/Derivation/",
		"Element/Maintain/CodegenOutput/Source/Output/Tier",
		"Element/Maintain/CodegenOutput/Source/Output/Transport",
	] {
		if Cleaned.contains(Needle) {
			return true;
		}
	}

	false
}

/// Whether one line names a retired Codegen source path.
fn Old_Codegen_Path(Line: &str) -> bool {
	for Needle in [
		"Element/Maintain/Codegen/Source",
		"CodegenGenerator",
		"Element/Maintain/CodegenContract/Source/Generator/",
		"Element/Maintain/CodegenContract/Source/Derivation/",
		"Element/Maintain/CodegenOutput/Source/Output/Tier",
		"Element/Maintain/CodegenOutput/Source/Output/Transport",
	] {
		if Line.contains(Needle) {
			return true;
		}
	}

	false
}

/// Every value that occurs more than once, in first-duplicate order.
fn Duplicates(Values: &[String]) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	let mut Seen: Vec<String> = Vec::new();

	for Value in Values {
		if Seen.contains(Value) {
			if !Out.contains(Value) {
				Out.push(Value.clone());
			}
		} else {
			Seen.push(Value.clone());
		}
	}

	Out
}

/// The first quoted field value following one prefix on a line.
fn Quoted_Field(Line: &str, Prefix: &str) -> Option<String> {
	let Rest = Line.split_once(Prefix)?.1;

	let End = Rest.find('"')?;

	Some(Rest[..End].to_string())
}

/// The quoted value of one `Field: "value"` entry anywhere on a line,
/// tolerating spacing around the colon.
fn Quoted_Field_Spaced(Line: &str, Field: &str) -> Option<String> {
	let mut Search = Line;

	loop {
		let Index = Search.find(Field)?;

		let Before = Search[..Index].chars().last();

		let After = &Search[Index + Field.len()..];

		if !Before.is_some_and(|Each| Each.is_ascii_alphanumeric() || Each == '_') {
			if let Some(Rest) = After
				.trim_start()
				.strip_prefix(':')
				.and_then(|Each| Each.trim_start().strip_prefix('"'))
			{
				let End = Rest.find('"')?;

				return Some(Rest[..End].to_string());
			}
		}

		Search = &Search[Index + Field.len()..];
	}
}

/// Whether one line names a moved Derive::<Context> module instead of its leaf
/// crate.
fn Moved_Derive(Line: &str) -> bool {
	let mut At = 0usize;

	while let Some(Start) = Line[At..].find("Derive::") {
		let Position = At + Start;

		let Before = Line[..Position].chars().last();

		let After = &Line[Position + "Derive::".len()..];

		let Name: String = After
			.chars()
			.take_while(|Each| Each.is_ascii_alphanumeric() || *Each == '_')
			.collect();

		let Preceded = Before.is_some_and(|Each| {
			Each.is_ascii_alphanumeric() || Each == '_' || Each == ':'
		});

		if !Preceded
			&& [
				"DTO",
				"Transport",
				"Reverse",
				"Editor",
				"SkyChannel",
				"Channel",
				"Implementation",
				"Handler",
				"Track",
				"Run",
				"Discard",
				"Surface",
				"FactKeys",
				"Stub",
				"Provider",
				"Runtime",
				"SkyEvent",
			]
			.contains(&Name.as_str())
		{
			return true;
		}

		At = Position + "Derive::".len();
	}

	false
}

/// Repository-relative path-like string literals in one source file.
fn Path_Literals(Text: &str) -> Vec<String> {
	let mut Out: Vec<String> = Vec::new();

	for Line in Text.lines() {
		let mut Rest = Line;

		while let Some(Start) = Rest.find('"') {
			let After = &Rest[Start + 1..];

			let Some(End) = After.find('"') else {
				break;
			};

			let Value = &After[..End];

			let Prefix =
				["Element/", "Substrate/", "Documentation/", "Dependency/"]
					.iter()
					.any(|Each| Value.starts_with(*Each));

			let Plain = Value.chars().all(|Each| {
				Each.is_ascii_alphanumeric()
					|| matches!(Each, '_' | '.' | '-' | '/')
			});

			if Prefix && Value.contains('/') && Plain {
				Out.push(Value.to_string());
			}

			Rest = &After[End + 1..];
		}
	}

	Out
}

/// Every file below one directory with one of the requested extensions.
fn Files(Directory: &Path, Extensions: &[&str]) -> Vec<PathBuf> {
	let mut Out: Vec<PathBuf> = Vec::new();

	let mut Stack: Vec<PathBuf> = vec![Directory.to_path_buf()];

	while let Some(At) = Stack.pop() {
		let Ok(Entries) = std::fs::read_dir(&At) else {
			continue;
		};

		for Entry in Entries.flatten() {
			let Path = Entry.path();

			if Path.is_dir() {
				if !matches!(
					Path.file_name().and_then(|Each| Each.to_str()),
					Some(
						"Target"
							| "target"
							| "node_modules"
							| ".git"
							| "Documentation"
					)
				) {
					Stack.push(Path);
				}
			} else if Path
				.extension()
				.and_then(|Each| Each.to_str())
				.is_some_and(|Each| Extensions.contains(&Each))
			{
				Out.push(Path);
			}
		}
	}

	Out
}

use std::path::{Path, PathBuf};
