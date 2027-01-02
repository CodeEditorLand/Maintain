//! # Validate::Check::Shape_Exhaustiveness: every VS Code shape maps to the SurfaceDescriptor primitive without functionality loss
//!
//! ## Contract
//!
//! - Derives the canonical `Common::Surface::Descriptor::Struct` rows through
//!   `DeriveTransport::Transport::Fn` and
//!   `DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn`, then
//!   checks every canonical VS Code shape family has a descriptor row (fail
//!   closed): `Store::Derived::MainThreadProtocol` shape members, transport
//!   manifest entries and channels, generated `EffectClaims` rows,
//!   `ProviderRegistration` families, `ObjectOwnership` families, `ContextKey`
//!   rows, `FeatureGraph` build/profile/feature/capability rows,
//!   `VSCodeDTSSurface` declaration rows, `Store::Derived::Surface` rows,
//!   `Common::IPC::Channel::Route::Swallow` rows and the
//!   `Store::Upstream::Contribution` families.
//! - A canonical member with no descriptor row, a descriptor row count that
//!   differs from its canonical owner count, or an unrepresented VS Code shape
//!   family is an `Error`; missing and extra rows fail closed.
//! - Functionality-loss checks: a `Missing` or `Stub` implementation without an
//!   owned `Disabled` decision is an `Error`; every enabled row must carry a
//!   concrete `Tests` anchor and non-empty `Provenance`; `Disabled` rows are
//!   reported separately as owned disable decisions.
//! - Projection freshness: the generated
//!   `Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs`
//!   and `Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts` must
//!   equal `Render::Rust::Fn`/`Render::TypeScript::Fn` of the derived rows when
//!   present; missing files are an `Info` pending generation. Published
//!   `Store::Derived::Container` rows must match the derived row ids and carry
//!   the `Summary` measurement row when present.
//! - `MUST` be read-only; the validator never writes or regenerates.
//!
//! ## Limits
//!
//! - Static derivation and file/store reads only; it does not compile, run or
//!   probe a packaged application. Upstream version/profile rows are reported
//!   unrepresented until the version-agnostic fact flow and build-profile
//!   projections fold them into `SurfaceDescriptor` (task-53/task-60/task-70).

/// Report VS Code shape exhaustiveness and functionality-preservation faults.
pub fn Run(Options: &Options::ValidateModelOptionsRow) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("shape-exhaustiveness");

	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Model = match ::DeriveTransport::Transport::Fn::Fn(&Root) {
		Ok(Model) => Model,

		Err(Why) => {
			Out.Error("derive", &format!("transport model: {Why:?}"));

			return Out;
		},
	};

	let Notice_Rows =
		match ::DeriveTransport::Transport::Project::SurfaceDescriptor::Derive::Fn(
			&Model, &Root,
		) {
			Ok(Rows) => Rows,

			Err(Why) => {
				Out.Error("derive", &Why);

				return Out;
			},
		};

	let Rows: Vec<Common::Surface::Descriptor::Struct> =
		Notice_Rows.iter().map(|Row| Row.Body.clone()).collect();

	match Common::Surface::Validate::Conform::Rows(&Rows) {
		Ok(()) => {
			Out.Pass(
				"conformance",
				&format!(
					"{} SurfaceDescriptor rows pass closure conformance",
					Rows.len()
				),
			)
		},

		Err(Why) => Out.Error("conformance", &Why),
	}

	let mut Ids: BBTreeSet<String> = BBTreeSet::new();

	let mut By_Source: BBTreeMap<String, usize> = BBTreeMap::new();

	for Row in &Rows {
		Ids.insert(Row.ID.clone());

		*By_Source.entry(Row.Source.clone()).or_insert(0) += 1;
	}

	let Source_Count =
		|Source: &str| -> usize { By_Source.get(Source).copied().unwrap_or(0) };

	// --- MainThreadProtocol shapes ---
	match Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::MainThreadProtocol,
	) {
		Ok(Protocol) => {
			let mut Required: Vec<String> = Vec::new();

			for Row in &Protocol {
				let Shape = Cell_Text(Row, "Shape");

				if Shape.is_empty() {
					continue;
				}

				let Method = match Cell_Text(Row, "Method") {
					Text if !Text.is_empty() => Text,

					_ => Row.Key.clone(),
				};

				if Method.is_empty() {
					continue;
				}

				Required.push(Common::Surface::Validate::Key(
					Common::Surface::Kind::Enum::MainThreadProtocol,
					&Shape,
					&Method,
				));
			}

			for Address in Missing_Addresses(&Ids, &Required) {
				Out.Error(
					"main-thread-protocol",

					&format!("VS Code MainThread shape member has no SurfaceDescriptor row (`{Address}`)"),
				);
			}

			let Actual = Source_Count("Store::Derived::MainThreadProtocol");

			if Actual != Required.len() {
				Out.Error(
					"main-thread-protocol",

					&format!("MainThreadProtocol descriptor rows {Actual} != canonical Store::Derived rows {}", Required.len()),
				);
			} else {
				Out.Pass(
					"main-thread-protocol",
					&format!(
						"{} MainThread shape members mapped to SurfaceDescriptor",
						Required.len()
					),
				);
			}
		},

		Err(Why) => {
			Out.Error(
				"main-thread-protocol",
				&format!("Store::Derived::MainThreadProtocol: {Why}"),
			)
		},
	}

	// --- Transport manifest entries and channels ---
	let mut Missing_Entries = 0usize;

	for Entry in &Model.Entries {
		let (Shape, Member) = Split_ID(&Entry.NoticeID);

		if !Rows.iter().any(|Row| Row.Shape == Shape && Row.Member == Member) {
			Missing_Entries += 1;

			if Missing_Entries <= 8 {
				Out.Error(
					"transport-entry",

					&format!("transport manifest entry `{}` has no SurfaceDescriptor row (`{Shape}.{Member}`)", Entry.NoticeID),
				);
			}
		}
	}

	let Entry_Count = Source_Count("Transport::Manifest::Entry");

	if Entry_Count != Model.Entries.len() {
		Out.Error(
			"transport-entry",
			&format!(
				"transport entry descriptor rows {Entry_Count} != manifest entries {}",
				Model.Entries.len()
			),
		);
	}

	if Missing_Entries == 0 && Entry_Count == Model.Entries.len() {
		Out.Pass(
			"transport-entry",
			&format!(
				"{} transport manifest entries mapped to SurfaceDescriptor",
				Model.Entries.len()
			),
		);
	}

	let mut Missing_Channels = 0usize;

	for Channel in &Model.Channels {
		let ID = Channel.NoticeID.clone();

		if !Rows.iter().any(|Row| Row.Shape == "Channel" && Row.Member == ID) {
			Missing_Channels += 1;

			if Missing_Channels <= 8 {
				Out.Error(
					"transport-channel",
					&format!(
						"transport channel `{ID}` has no SurfaceDescriptor row"
					),
				);
			}
		}
	}

	let Channel_Count = Source_Count("Transport::Manifest::Channel");

	if Channel_Count != Model.Channels.len() {
		Out.Error(
			"transport-channel",
			&format!(
				"transport channel descriptor rows {Channel_Count} != manifest channels {}",
				Model.Channels.len()
			),
		);
	}

	if Missing_Channels == 0 && Channel_Count == Model.Channels.len() {
		Out.Pass(
			"transport-channel",
			&format!(
				"{} transport channels mapped to SurfaceDescriptor",
				Model.Channels.len()
			),
		);
	}

	// --- EffectClaims shapes ---
	match Store::Upstream::EffectClaim::Read(
		&Root.join(Common::Profile::Layout::Build::StoreFile::Const),
	) {
		Ok(Claims) => {
			let mut Unique: Vec<(String, String, String)> = Claims
				.iter()
				.map(|Each| {
					(
						Each.Domain.clone(),
						Each.Method.clone(),
						Each.Kind.clone(),
					)
				})
				.collect();

			Unique.sort();

			Unique.dedup();

			let mut Required: Vec<String> = Vec::new();

			for (Domain, Pattern, Kind) in &Unique {
				Required.push(Common::Surface::Validate::Key(
					Common::Surface::Kind::Enum::Effect,
					Domain,
					&format!("{Pattern}:{Kind}"),
				));
			}

			for Address in Missing_Addresses(&Ids, &Required) {
				Out.Error(
					"effect-claims",
					&format!(
						"EffectClaims row has no SurfaceDescriptor row (`{Address}`)"
					),
				);
			}

			let Actual = Source_Count("Store::Upstream::EffectClaim");

			if Actual != Unique.len() {
				Out.Error(
					"effect-claims",
					&format!(
						"EffectClaims descriptor rows {Actual} != canonical unique claims {}",
						Unique.len()
					),
				);
			} else {
				Out.Pass(
					"effect-claims",
					&format!(
						"{} unique EffectClaims rows mapped to SurfaceDescriptor",
						Unique.len()
					),
				);
			}
		},

		Err(Why) => {
			Out.Error("effect-claims", &format!("EffectClaim rows: {Why}"))
		},
	}

	// --- ProviderRegistration families ---
	let Provider_Required: Vec<String> = Common::Provider::Registration::Rows
		.iter()
		.map(|ProviderRow| {
			Common::Surface::Validate::Key(
				Common::Surface::Kind::Enum::Provider,
				"Provider",
				ProviderRow.Name,
			)
		})
		.collect();

	for Address in Missing_Addresses(&Ids, &Provider_Required) {
		Out.Error(
			"provider-registration",
			&format!(
				"provider family has no SurfaceDescriptor row (`{Address}`)"
			),
		);
	}

	let Provider_Count = Source_Count("Common::Provider::Registration");

	if Provider_Count != Provider_Required.len() {
		Out.Error(
			"provider-registration",
			&format!(
				"provider descriptor rows {Provider_Count} != ProviderRegistration rows {}",
				Provider_Required.len()
			),
		);
	} else {
		Out.Pass(
			"provider-registration",
			&format!(
				"{} provider families mapped to SurfaceDescriptor",
				Provider_Required.len()
			),
		);
	}

	// --- ObjectOwnership families ---
	let Object_Count = Source_Count("Common::ObjectOwnership::Table::Rows");

	if Object_Count != Common::ObjectOwnership::Table::Rows.len() {
		Out.Error(
			"object-ownership",

			&format!("object-ownership descriptor rows {Object_Count} != ObjectOwnership rows {}", Common::ObjectOwnership::Table::Rows.len()),
		);
	} else {
		Out.Pass(
			"object-ownership",
			&format!(
				"{} object-ownership families mapped to SurfaceDescriptor",
				Object_Count
			),
		);
	}

	// --- Context keys ---
	let Context_Keys: Vec<String> =
		match Common::Generated::IdentifierVocabulary::View::Fn(&Store_Path) {
			Ok(Catalog) => Catalog
				.Identifiers(
					Common::Generated::IdentifierVocabulary::Vocabulary::ContextKey,
				)
				.into_iter()
				.map(|Each| Each.to_string())
				.collect(),

			Err(Why) => {
				Out.Error(
					"context-key",
					&format!("identifier vocabulary store: {Why}"),
				);

				Vec::new()
			},
		};

	let Context_Required: Vec<String> = Context_Keys
		.iter()
		.map(|Key| {
			Common::Surface::Validate::Key(
				Common::Surface::Kind::Enum::State,
				"ContextKey",
				Key.as_str(),
			)
		})
		.collect();

	for Address in Missing_Addresses(&Ids, &Context_Required) {
		Out.Error(
			"context-key",
			&format!("context key has no SurfaceDescriptor row (`{Address}`)"),
		);
	}

	let Context_Count =
		Source_Count("Store::Derived::IdentifierVocabulary::ContextKey");

	if Context_Count != Context_Required.len() {
		Out.Error(
			"context-key",
			&format!(
				"context-key descriptor rows {Context_Count} != ContextKey rows {}",
				Context_Required.len()
			),
		);
	} else {
		Out.Pass(
			"context-key",
			&format!(
				"{} context keys mapped to SurfaceDescriptor",
				Context_Required.len()
			),
		);
	}

	// --- FeatureGraph build/profile/feature/capability rows ---
	match Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::FeatureGraph,
	) {
		Ok(Graph_Rows) => {
			let mut Required: Vec<String> = Vec::new();

			for Row in &Graph_Rows {
				let Some((Prefix, Rest)) = Row.Key.split_once('/') else {
					continue;
				};

				if Prefix == "Edge" {
					continue;
				}

				Required.push(Common::Surface::Validate::Key(
					Common::Surface::Kind::Enum::BuildDerivation,
					Prefix,
					Rest,
				));
			}

			if Required.is_empty() {
				Out.Error(
					"build-profile-shape",

					"FeatureGraph has no build/profile/feature/capability rows; run `Maintain Codegen Transport` / FeatureCore derive",
				);
			}

			for Address in Missing_Addresses(&Ids, &Required) {
				Out.Error(
					"build-profile-shape",
					&format!(
						"FeatureGraph shape has no SurfaceDescriptor row (`{Address}`)"
					),
				);
			}

			let Actual = Source_Count("Store::Derived::FeatureGraph");

			if Actual != Required.len() {
				Out.Error(
					"build-profile-shape",
					&format!(
						"FeatureGraph descriptor rows {Actual} != canonical rows {}",
						Required.len()
					),
				);
			} else if !Required.is_empty() {
				Out.Pass(
					"build-profile-shape",
					&format!(
						"{} FeatureGraph build/profile/feature/capability rows mapped",
						Required.len()
					),
				);
			}
		},

		Err(Why) => {
			Out.Error(
				"build-profile-shape",
				&format!("Store::Derived::FeatureGraph: {Why}"),
			)
		},
	}

	// --- vscode.d.ts declaration kinds ---
	match Store::Upstream::VSCodeDTSSurface::Read(&Store_Path) {
		Ok(Dts_Rows) => {
			let mut Required: Vec<String> = Vec::new();

			for Dts in &Dts_Rows {
				Required.push(Common::Surface::Validate::Key(
					Common::Surface::Kind::Enum::ExtensionAPI,
					&Dts.Namespace,
					&format!("{}#{}", Dts.Name, Dts.Index),
				));
			}

			for Address in Missing_Addresses(&Ids, &Required) {
				Out.Error(
					"vscode-dts",
					&format!(
						"vscode.d.ts declaration has no SurfaceDescriptor row (`{Address}`)"
					),
				);
			}

			let Actual = Source_Count("Store::Upstream::VSCodeDTSSurface");

			if Actual != Required.len() {
				Out.Error(
					"vscode-dts",
					&format!(
						"vscode.d.ts descriptor rows {Actual} != VSCodeDTSSurface rows {}",
						Required.len()
					),
				);
			} else {
				Out.Pass(
					"vscode-dts",
					&format!(
						"{} vscode.d.ts declaration rows mapped to SurfaceDescriptor",
						Required.len()
					),
				);
			}
		},

		Err(Why) => {
			Out.Error(
				"vscode-dts",
				&format!("Store::Upstream::VSCodeDTSSurface: {Why}"),
			)
		},
	}

	// --- Derived workbench/UI Surface rows ---
	match Store::Derived::Read::Fn(
		&Store_Path,
		Store::Derived::Kind::DerivedKindEnum::Surface,
	) {
		Ok(Surface_Rows) => {
			// Generated and Override rows merge by Surface into one `Surface`
			// descriptor row, so the expected set is the distinct Surface
			// column values; Native handler rows project into the
			// `SurfaceNative` family.
			let mut Expected: BBTreeSet<String> = BBTreeSet::new();

			for Row in &Surface_Rows {
				if Row.Key == "Summary" {
					continue;
				}

				let Row_Kind = Cell_Text(Row, "RowKind");

				if Row_Kind == "Native" {
					continue;
				}

				let Surface = match Cell_Text(Row, "Surface") {
					Text if !Text.is_empty() => Text,

					_ => Row.Key.clone(),
				};

				let Shape =
					Surface.split('/').next().unwrap_or("Surface").to_string();

				Expected.insert(Surface.clone());

				if !Rows
					.iter()
					.any(|Each| Each.Shape == Shape && Each.Member == Surface)
				{
					Out.Error(
						"surface-row",
						&format!(
							"derived Surface row `{}` has no SurfaceDescriptor row",
							Row.Key
						),
					);
				}
			}

			let Actual =
				Rows.iter().filter(|Row| Row.Family == "Surface").count();

			if Actual != Expected.len() {
				Out.Error(
					"surface-row",
					&format!(
						"Surface descriptor rows {Actual} != derived Surface rows {}",
						Expected.len()
					),
				);
			} else {
				Out.Pass(
					"surface-row",
					&format!(
						"{} derived Surface rows mapped to SurfaceDescriptor",
						Expected.len()
					),
				);
			}
		},

		Err(Why) => {
			Out.Error("surface-row", &format!("Store::Derived::Surface: {Why}"))
		},
	}

	// --- Swallow routing policy rows ---
	let Swallow_Required: Vec<String> = Common::IPC::Channel::Route::Swallow
		.iter()
		.map(|(Pattern, ..)| {
			Common::Surface::Validate::Key(
				Common::Surface::Kind::Enum::HostBoundaryIPC,
				"Swallow",
				*Pattern,
			)
		})
		.collect();

	for Address in Missing_Addresses(&Ids, &Swallow_Required) {
		Out.Error(
			"swallow-policy",
			&format!(
				"Swallow policy row has no SurfaceDescriptor row (`{Address}`)"
			),
		);
	}

	let Swallow_Count = Source_Count("Common::IPC::Channel::Route::Swallow");

	if Swallow_Count != Swallow_Required.len() {
		Out.Error(
			"swallow-policy",
			&format!(
				"Swallow descriptor rows {Swallow_Count} != Swallow rows {}",
				Swallow_Required.len()
			),
		);
	} else {
		Out.Pass(
			"swallow-policy",
			&format!(
				"{} Swallow policy rows mapped to SurfaceDescriptor",
				Swallow_Required.len()
			),
		);
	}

	// --- Upstream contribution shapes (fail closed when unrepresented) ---
	match Store::Upstream::Contribution::Read(&Store_Path) {
		Ok(Fact) => {
			let Total = Fact.ConfigurationKeys.len()
				+ Fact.Views.len()
				+ Fact.ViewContainers.len()
				+ Fact.ContextKeys.len()
				+ Fact.APIProposals.len()
				+ Fact.WorkbenchModules.len();

			let Represented = Source_Count("Store::Upstream::Contribution");

			if Total > 0 && Represented == 0 {
				Out.Error(
					"unrepresented-shape",

					&format!(
						"VS Code contribution shapes ({Total} rows: ConfigurationKeys={}, Views={}, ViewContainers={}, ContextKeys={}, APIProposals={}, WorkbenchModules={}) have no SurfaceDescriptor rows; fold them into DeriveTransport::Transport::Project::SurfaceDescriptor (task-52/task-70)",

						Fact.ConfigurationKeys.len(),

						Fact.Views.len(),

						Fact.ViewContainers.len(),

						Fact.ContextKeys.len(),

						Fact.APIProposals.len(),

						Fact.WorkbenchModules.len(),
					),
				);
			} else if Total > 0 {
				Out.Pass(
					"contribution-shapes",

					&format!("{Represented} SurfaceDescriptor rows represent {Total} contribution shape rows"),
				);
			}

			let Extra_Context_Keys = Fact
				.ContextKeys
				.iter()
				.filter(|Context| {
					!Context_Keys.iter().any(|Key| Key == &Context.ID)
				})
				.count();

			let Shape_Count = |Shape: &str| -> usize {
				Rows.iter()
					.filter(|Row| {
						Row.Source == "Store::Upstream::Contribution"
							&& Row.Shape == Shape
					})
					.count()
			};

			for (Shape, Expected) in [
				("ConfigurationKey", Fact.ConfigurationKeys.len()),
				("View", Fact.Views.len()),
				("ViewContainer", Fact.ViewContainers.len()),
				("ContextKey", Extra_Context_Keys),
				("APIProposal", Fact.APIProposals.len()),
				("WorkbenchModule", Fact.WorkbenchModules.len()),
			] {
				let Actual = Shape_Count(Shape);

				if Actual != Expected {
					Out.Error(
						"unrepresented-shape",

						&format!(
							"contribution shape `{Shape}`: {Actual} SurfaceDescriptor row(s) != {Expected} canonical Contribution row(s)"
						),
					);
				}
			}

			if !(Total > 0 && Represented == 0) {
				Out.Pass(
					"contribution-family-counts",

					&format!(
						"ConfigurationKey={} View={} ViewContainer={} ContextKey={} APIProposal={} WorkbenchModule={} rows match canonical Contribution counts",

						Shape_Count("ConfigurationKey"),

						Shape_Count("View"),

						Shape_Count("ViewContainer"),

						Shape_Count("ContextKey"),

						Shape_Count("APIProposal"),

						Shape_Count("WorkbenchModule"),
					),
				);
			}

			let mut Missing_Keys: Vec<String> = Vec::new();

			for Context in &Fact.ContextKeys {
				let Address = Common::Surface::Validate::Key(
					Common::Surface::Kind::Enum::State,
					"ContextKey",
					&Context.ID,
				);

				if !Ids.contains(&Address) {
					Missing_Keys.push(Context.ID.clone());
				}
			}

			if !Missing_Keys.is_empty() {
				Out.Error(
					"unrepresented-shape",

					&format!(
						"{} contribution context key(s) have no SurfaceDescriptor row (first: {})",

						Missing_Keys.len(),

						Missing_Keys.iter().take(5).cloned().collect::<Vec<_>>().join(", ")
					),
				);
			}
		},

		Err(Why) => {
			Out.Error(
				"contribution-shapes",
				&format!("Store::Upstream::Contribution: {Why}"),
			)
		},
	}

	// --- Upstream version shape ---
	match Store::Upstream::FactSnapshot::Read_Manifest(&Store_Path) {
		Ok(Manifest) => {
			let Version = Manifest.Upstream.Version.clone();

			if Version.trim().is_empty() {
				Out.Error(
					"version-shape",
					"fact snapshot has no upstream version",
				);
			} else {
				let Represented = Rows.iter().any(|Row| {
					(Row.Source == "Store::Upstream::FactSnapshot"
						&& Row.Shape == "Version"
						&& Row.Member == Version)
						|| Row.Provenance.contains(&Version)
				});

				if !Represented {
					Out.Error(
						"version-shape",

						&format!("upstream version `{Version}` is not represented by a Version SurfaceDescriptor row (Source Store::Upstream::FactSnapshot) or provenance; fold FactSnapshot version/digest provenance into SurfaceDescriptor (task-60/task-70)"),
					);
				} else {
					Out.Pass(
						"version-shape",
						&format!(
							"upstream version `{Version}` represented in SurfaceDescriptor"
						),
					);
				}
			}
		},

		Err(Why) => {
			Out.Error(
				"version-shape",
				&format!("Store::Upstream::FactSnapshot: {Why}"),
			)
		},
	}

	// --- VS Code command registrations ---
	match Store::Contract::Command::Read(&Store_Path) {
		Ok(Commands) => {
			if !Commands.is_empty() {
				let mut Unique: BBTreeSet<String> = BBTreeSet::new();

				for Command in &Commands {
					if !Command.ID.is_empty() {
						Unique.insert(Command.ID.clone());
					}
				}

				let Actual = Rows
					.iter()
					.filter(|Row| {
						Row.Source == "Store::Contract::Command"
							|| Row.Family == "Command"
					})
					.count();

				if Actual != Unique.len() {
					Out.Error(
						"unrepresented-shape",

						&format!(
							"{} VS Code command registration rows have {Actual} SurfaceDescriptor Command rows (expected {} unique command ids); fold commands into DeriveTransport::Transport::Project::SurfaceDescriptor (task-70/task-52)",

							Commands.len(),

							Unique.len()
						),
					);
				} else {
					Out.Pass(
						"commands",

						&format!("{} VS Code command registrations represented by {} unique Command SurfaceDescriptor rows", Commands.len(), Unique.len()),
					);
				}
			}
		},

		Err(Why) => {
			Out.Error("commands", &format!("Store::Contract::Command: {Why}"))
		},
	}

	// --- Menu items and keybinding rules ---
	match Store::Inventory::Menu::Read(&Store_Path) {
		Ok(Menu_Rows) => {
			let Actual = Rows
				.iter()
				.filter(|Row| {
					Row.Source == "Store::Inventory::Menu"
						&& Row.Shape == "Menu"
				})
				.count();

			if Actual != Menu_Rows.len() {
				Out.Error(
					"unrepresented-shape",

					&format!("{} VS Code menu append rows have {Actual} SurfaceDescriptor Menu rows; fold menus into DeriveTransport::Transport::Project::SurfaceDescriptor (task-70/task-52)", Menu_Rows.len()),
				);
			} else if !Menu_Rows.is_empty() {
				Out.Pass(
					"contribution-menu",
					&format!(
						"{} VS Code menu append rows mapped to SurfaceDescriptor",
						Menu_Rows.len()
					),
				);
			}
		},

		Err(Why) => {
			Out.Error(
				"contribution-menu",
				&format!("Store::Inventory::Menu: {Why}"),
			)
		},
	}

	match Store::Inventory::Keybinding::Read(&Store_Path) {
		Ok(Keybinding_Rows) => {
			let Actual = Rows
				.iter()
				.filter(|Row| {
					Row.Source == "Store::Inventory::Keybinding"
						&& Row.Shape == "Keybinding"
				})
				.count();

			if Actual != Keybinding_Rows.len() {
				Out.Error(
					"unrepresented-shape",

					&format!("{} VS Code keybinding rows have {Actual} SurfaceDescriptor Keybinding rows; fold keybindings into DeriveTransport::Transport::Project::SurfaceDescriptor (task-70/task-52)", Keybinding_Rows.len()),
				);
			} else if !Keybinding_Rows.is_empty() {
				Out.Pass(
					"contribution-keybinding",
					&format!(
						"{} VS Code keybinding rows mapped to SurfaceDescriptor",
						Keybinding_Rows.len()
					),
				);
			}
		},

		Err(Why) => {
			Out.Error(
				"contribution-keybinding",
				&format!("Store::Inventory::Keybinding: {Why}"),
			)
		},
	}

	// --- vscode.d.ts declared schema kinds (TypeShape/taxonomy or descriptor
	// representation) ---
	let mut Taxonomy_Valid = false;

	match Store::Upstream::VSCodeType::Read(&Store_Path) {
		Ok(Type_Rows) => {
			if !Type_Rows.is_empty() {
				let mut Kinds: BBTreeSet<String> = BBTreeSet::new();

				let mut Catalog =
					Common::Surface::TypeShape::ShapeFactCatalog::New();

				let mut Mapped = 0usize;

				for Row in &Type_Rows {
					Kinds.insert(Row.Kind.clone());

					if let Some(Kind) = Declaration_Kind(&Row.Kind) {
						Catalog.Push(
							Common::Surface::TypeShape::Extract::Declaration(
								&Row.Name,
								Kind,
								&Row.Name,
								"Common::Surface::TypeShape",
								"Common::Surface",
								1,
							),
						);

						Mapped += 1;
					}
				}

				Taxonomy_Valid = Mapped == Type_Rows.len()

					&& Catalog.Len() == Type_Rows.len()

					&& Common::Surface::Validate::Catalog(
						&Catalog,

						&[Common::Surface::TypeShape::ShapeCategory::Enum::Declaration],
					)
					.is_ok();

				let Descriptor_Represented = Rows.iter().any(|Row| {
					Row.Source == "Store::Upstream::VSCodeType"
						|| Row.Source == "Store::Upstream::VSCodeDTS"
						|| Row.Source == "Common::Surface::TypeShape"
						|| Row.Source == "Common::Surface::TypeShape"
				});

				if !Taxonomy_Valid && !Descriptor_Represented {
					Out.Error(
						"unrepresented-shape",

						&format!(
							"{} vscode.d.ts declared schema rows (kinds: {}) have no Common::Surface::TypeShape NodeKind::Type catalog facts or SurfaceDescriptor rows; fold the normalized TypeShape declarations into the taxonomy/SurfaceDescriptor (task-56/task-68/task-70)",

							Type_Rows.len(),

							Kinds.iter().cloned().collect::<Vec<_>>().join(", ")
						),
					);
				} else {
					Out.Pass(
						"vscode-dts-kinds",
						&format!(
							"{} vscode.d.ts declared schema rows across {} kind(s) represented ({})",
							Type_Rows.len(),
							Kinds.len(),
							match Taxonomy_Valid {
								true =>
									"Common::Surface::TypeShape NodeKind::Type catalog",

								false => "SurfaceDescriptor rows",
							}
						),
					);
				}
			}
		},

		Err(Why) => {
			Out.Error(
				"vscode-dts-kinds",
				&format!("Store::Upstream::VSCodeType: {Why}"),
			)
		},
	}

	match Store::Upstream::VSCodeDTS::Read(&Store_Path) {
		Ok(Inventory_Rows) => {
			let Total: usize = Inventory_Rows
				.iter()
				.map(|Row| Row.Namespaces + Row.Declarations + Row.Members)
				.sum();

			if Total > 0
				&& Source_Count("Store::Upstream::VSCodeDTSSurface") == 0
				&& !Taxonomy_Valid
			{
				Out.Error(
					"unrepresented-shape",

					&format!("vscode.d.ts inventory reports {Total} exported declarations but no VSCodeDTSSurface descriptor rows or Common::Surface::TypeShape catalog facts exist"),
				);
			} else if Total > 0 {
				Out.Pass(
					"vscode-dts-inventory",

					&format!(
						"vscode.d.ts inventory ({Total} declarations) represented ({} VSCodeDTSSurface descriptor rows, taxonomy catalog={Taxonomy_Valid})",

						Source_Count("Store::Upstream::VSCodeDTSSurface")
					),
				);
			}
		},

		Err(Why) => {
			Out.Error(
				"vscode-dts-inventory",
				&format!("Store::Upstream::VSCodeDTS: {Why}"),
			)
		},
	}

	// --- Functionality-loss and evidence checks ---
	let mut Disabled = 0usize;

	let mut Loss = 0usize;

	for Row in &Rows {
		if Row.Implementation.Is_Disabled() {
			Disabled += 1;

			continue;
		}

		if Row.Implementation.Is_Missing_Or_Stub() {
			Loss += 1;

			Out.Error(
				"functionality-loss",
				&format!(
					"`{}` has implementation {} without an owned Disabled decision",
					Row.ID,
					Row.Implementation.As_Str()
				),
			);
		}

		if Row.Tests.trim().is_empty()
			|| Row.Tests == "None"
			|| Row.Tests == "Pending"
		{
			Out.Error(
				"evidence-missing",
				&format!("`{}` has no concrete Tests anchor", Row.ID),
			);
		}

		if Row.Provenance.trim().is_empty() {
			Out.Error(
				"provenance-missing",
				&format!("`{}` has no provenance", Row.ID),
			);
		}
	}

	if Disabled > 0 {
		Out.Info(
			"disabled-owned",

			&format!("{Disabled} SurfaceDescriptor row(s) are explicitly Disabled (owned disable decisions, excluded from Missing/Stub)"),
		);
	}

	if Loss == 0 {
		Out.Pass(
			"functionality-loss",
			"no Missing/Stub SurfaceDescriptor rows without owned Disabled decisions",
		);
	}

	// --- Generated projection freshness ---
	let Rust_Path = "Element/Mountain/Configuration/Generated/Transport/SurfaceDescriptor.rs";

	let Ts_Path =
		"Element/Wind/Source/Transport/Generated/SurfaceDescriptor.ts";

	let Rust_Text = match ::DeriveTransport::Transport::Project::SurfaceDescriptor::Render::Rust::Fn(&Notice_Rows) {
		Ok(Text) => Some(Text),

		Err(Why) => {
			Out.Error("projection-render", &Why);

			None
		},
	};

	let Ts_Text =
		match ::DeriveTransport::Transport::Project::SurfaceDescriptor::Render::TypeScript::Fn(
			&Notice_Rows,
		) {
			Ok(Text) => Some(Text),

			Err(Why) => {
				Out.Error("projection-render", &Why);

				None
			},
		};

	for (Path, Expected) in
		[(Rust_Path, Rust_Text.as_deref()), (Ts_Path, Ts_Text.as_deref())]
	{
		let Some(Expected) = Expected else {
			continue;
		};

		match Hosted::Scan::File::Text(&Root.join(Path)) {
			Ok(Text) => {
				if Text.as_ref() != Expected {
					Out.Error(
						"projection-stale",

						&format!("{Path} differs from the fresh SurfaceDescriptor projection; run `cargo run -q -p Maintain -- Codegen Transport`"),
					);
				} else {
					Out.Pass(
						"projection-fresh",

						&format!("{Path} equals the fresh SurfaceDescriptor projection"),
					);
				}
			},

			Err(_) => Out.Info(
				"projection-pending",

				&format!("{Path} is not generated yet; run `cargo run -q -p Maintain -- Codegen Transport`"),
			),
		}
	}

	// --- Published redb row parity ---
	match Store::Derived::Read::Fn(&Store_Path, Store::Derived::Kind::DerivedKindEnum::Container) {
		Ok(Stored) if !Stored.is_empty() => {
			let mut Stored_Ids:BBTreeSet<String> = BBTreeSet::new();

			let mut Has_Summary = false;

			for Row in &Stored {
				if Row.Key == "Summary" {
					Has_Summary = true;
				} else if Row.Column_Text("RowKind") == "Edge"
					|| Row.Column_Text("RowKind") == "GraphSummary"
				{
					continue;
				} else {
					Stored_Ids.insert(Row.Key.clone());
				}
			}

			let mut Missing = 0usize;

			let mut Extra = 0usize;

			for Row in &Rows {
				if !Stored_Ids.contains(&Row.ID) {
					Missing += 1;

					if Missing <= 8 {
						Out.Error(
							"redb-parity",

							&format!("derived row `{}` is missing from Store::Derived::Container", Row.ID),
						);
					}
				}
			}

			for ID in &Stored_Ids {
				if !Ids.contains(ID) {
					Extra += 1;

					if Extra <= 8 {
						Out.Error(
							"redb-parity",

							&format!("stored SurfaceDescriptor row `{ID}` is not in the fresh derivation"),
						);
					}
				}
			}

			if !Has_Summary {
				Out.Error("redb-parity", "Store::Derived::Container has no Summary measurement row");
			}

			if Missing == 0 && Extra == 0 && Has_Summary {
				Out.Pass(
					"redb-parity",

					&format!("{} stored SurfaceDescriptor rows match the fresh derivation", Stored_Ids.len()),
				);
			} else if Missing > 8 || Extra > 8 {
				Out.Error(
					"redb-parity",

					&format!("Store::Derived::Container differs from the fresh derivation: {Missing} missing, {Extra} extra"),
				);
			}
		},

		Ok(_) => Out.Info(
			"redb-pending",

			"Store::Derived::Container is empty; run `cargo run -q -p Maintain -- Codegen Transport`",
		),

		Err(Why) => Out.Info(
			"redb-pending",

			&format!("Store::Derived::Container unavailable: {Why}"),
		),
	}

	Out
}

/// Map a declared schema kind spelling to the normalized taxonomy declaration
/// kind.
fn Declaration_Kind(
	Raw: &str,
) -> Option<Common::Surface::TypeShape::DeclarationKind::Enum> {
	use Common::Surface::TypeShape::DeclarationKind::Enum;

	match Raw.trim().to_ascii_lowercase().as_str() {
		"interface" => Some(Enum::Interface),

		"class" => Some(Enum::Class),

		"enum" => Some(Enum::Enum),

		"const" => Some(Enum::Const),

		"function" => Some(Enum::Function),

		"type" | "typealias" | "type alias" | "alias" => Some(Enum::Alias),

		"namespace" => Some(Enum::Namespace),

		"event" => Some(Enum::Event),

		"variable" => Some(Enum::Variable),

		_ => None,
	}
}

/// Canonical addresses that have no derived descriptor row.
fn Missing_Addresses(
	Ids: &BBTreeSet<String>,

	Required: &[String],
) -> Vec<String> {
	Required
		.iter()
		.filter(|Address| !Ids.contains(Address.as_str()))
		.cloned()
		.collect()
}

/// Split a source row id at its last `/` into shape and member.
fn Split_ID(ID: &str) -> (String, String) {
	match ID.rsplit_once('/') {
		Some((Head, Tail)) => (Head.to_string(), Tail.to_string()),

		None => ("Root".to_string(), ID.to_string()),
	}
}

/// Read one text column of a derived row, or the empty string.
fn Cell_Text(Row: &Store::Derived::Row::DerivedRowType, Name: &str) -> String {
	Row.Values
		.iter()
		.find(|Each| Each.Name == Name)
		.map(|Column| {
			match &Column.Value {
				Store::Derived::Value::DerivedValueEnum::Text(Text) => {
					Text.clone()
				},

				_ => String::new(),
			}
		})
		.unwrap_or_default()
}

#[cfg(test)]
mod Test {
	use bbtree::unsync::BBTreeSet;

	use super::Missing_Addresses;

	#[test]
	fn Missing_Addresses_Reports_Missing_Shape_And_Accepts_Present_Shape() {
		let mut Ids: BBTreeSet<String> = BBTreeSet::new();

		Ids.insert(String::from("MainThreadProtocol:Shape.Method"));

		let Required = vec![
			String::from("MainThreadProtocol:Shape.Method"),
			String::from("MainThreadProtocol:Shape.Missing"),
		];

		assert_eq!(
			Missing_Addresses(&Ids, &Required),
			vec![String::from("MainThreadProtocol:Shape.Missing")]
		);
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};
use ::ValidateModel::{Options, Report};
