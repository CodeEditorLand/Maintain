//! # Validate::Check::Inventory_Drift: hand-maintained inventories against canonical facts
//!
//! ## Contract
//!
//! - `Run(Options) -> Report`: read-only drift gate for first-party tables that
//!   restate canonical facts:
//!   - `relay-facts`: generated `MainThreadProtocol.ts` rows
//!     (`MainThreadMethodTable`, `MainThreadLegacyWireRows`,
//!     `MainThreadSCMSurfaces` and `MainThreadAmbiguousNames`) against the
//!     typed `Store::Upstream::VSCodeProtocol` rows and the generated
//!     `MainThreadProtocol.ts` inventory (`MainThreadMethodRows`); every
//!     canonical shape/method with methods must have an ownership row and an
//!     explicit generated wire row, every non-canonical table row must be an
//!     explicit generated legacy row, and every stripped name shared by several
//!     shapes must be classified by an explicit row or
//!     `MainThreadAmbiguousNames`.
//!   - `swallow-map`: the generated DispatchGraph `Swallow/<pattern>` policy
//!     rows must equal the projection of Common's single `Route::Swallow`
//!     declaration; Common rows absent from the policy rows are reported as
//!     warnings.
//!   - `effect-claims`: generated Mountain `EffectClaims.rs` rows (resolved
//!     through the compact `STRINGS` pool and `ROW_DOMAIN`/`ROW_METHOD`/
//!     `ROW_KIND` columns) and the `EffectClaimCount` pin must equal the typed
//!     `Store::Upstream::EffectClaim` rows in `Target/Knowledge.redb`.
//!   - `asset-tables`: generated `Asset/Tables.rs` compact MIME rows (through
//!     its `STRINGS`/`MIME_COLUMNS` tables) must equal
//!     `Substrate/Hosted/Source/MIME/FromExtension.rs` `ROWS`, and generated
//!     `Sky/Source/Generated/Asset/Themes.ts` rows must equal the theme
//!     contributions in the typed `Store::Upstream::Contribution` rows in
//!     `Target/Knowledge.redb`.
//!   - `directory-fence`: hand-written directory skip lists are compared with
//!     the shared `Runtime/Walk/Skip` fence; drift is a warning so the
//!     duplicate lists can be retired in favour of the shared owner.
//! - `MUST` be read-only and reuse the existing OXC table readers
//!   (`Derive::Relay::Record::Table::Fn::Fn`,
//!   `Derive::Relay::Source::MainContext::Fn::Fn`) and `ValidateModel::Repository`
//!   readers; never write or regenerate facts.
//! - Unclassified canonical surfaces and stale table rows are `Error` rows;
//!   redundant allowlist entries and duplicate directory fences are `Warning`
//!   rows. The process fails when any `Error` remains.
//!
//! ## Limits
//!
//! - `SCMHistoryMethodTable.ts` is a pure derivation of the generated
//!   `ReverseAdapters.ts` codec rows and `ReversePolicy.ts` route facts (it
//!   throws on a missing or ambiguous route fact at load), so it is not
//!   restated here; the generated reverse artifacts own that parity.
//! - Generated table digests are not recomputed; row sets are compared.
//! - The handler helper allowlist `DeriveHandler::Handler::Extract::Contract::Skip` is
//!   an authored decomposition list, not a fact projection, and is not
//!   classified here.

/// Run every inventory drift check.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("inventory-drift");

	let Store = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Canonical = match Store::Upstream::VSCodeProtocol::Read(&Store) {
		Ok(Facts) => Read_Canonical(&Facts),

		Err(Why) => {
			Out.Error("relay-facts", &format!("vscode protocol rows: {Why}"));

			Canonical_Shape { Shapes:BBTreeMap::new() }
		},
	};

	if !Canonical.Shapes.is_empty() {
		Check_Relay(&Root, &Canonical, &mut Out);
	}

	Check_Swallow(&Root, &mut Out);

	Check_Effect_Claims(&Root, &mut Out);

	Check_Asset_Tables(&Root, &mut Out);

	Check_Directory_Fence(&Root, &mut Out);

	Out
}

/// Canonical MainThread shapes and their methods from Rest's protocol fact.
struct Canonical_Shape {
	Shapes:BBTreeMap<String, BBTreeSet<String>>,
}

/// Read the typed channel shapes and their method names.
fn Read_Canonical(
	Facts:&Store::Upstream::VSCodeProtocol::Fact,
) -> Canonical_Shape {
	let mut Shapes:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for Channel in &Facts.Channels {
		if Channel.Shape.is_empty() {
			continue;
		}

		let Set = Shapes.entry(Channel.Shape.clone()).or_default();

		for Method in &Channel.Methods {
			Set.insert(Method.clone());
		}
	}

	Canonical_Shape { Shapes }
}

/// Validate generated `MainThreadProtocol.ts` rows, legacy rows, fallback
/// lists and its `MainThreadMethodRows` inventory.
fn Check_Relay(
	Root:&std::path::Path,

	Canonical:&Canonical_Shape,

	Out:&mut Report::Report,
) {
	let Table_Path = Root
		.join("Element/Cocoon/Source/Protocol/Generated/MainThreadProtocol.ts");

	let Table_Text = match Hosted::Scan::File::Text(&Table_Path)
		.map_err(|Why| format!("{}: {Why}", Table_Path.display()))
	{
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("relay-facts", &format!("MainThreadProtocol.ts: {Why}"));

			return;
		},
	};

	let Table = match ::Derive::Relay::Record::Table::Fn::Fn(
		&Table_Text,
		"MainThreadProtocol.ts",
	) {
		Ok(Table) => Table,

		Err(Problems) => {
			for Problem in Problems {
				Out.Error("relay-facts", &Problem);
			}

			return;
		},
	};

	let Context = match ::Derive::Relay::Source::MainContext::Fn::Fn(
		&Table_Text,
		"MainThreadProtocol.ts",
	) {
		Ok(Context) => Context,

		Err(Problems) => {
			for Problem in Problems {
				Out.Error("relay-facts", &Problem);
			}

			return;
		},
	};

	let mut Problems:Vec<String> = Vec::new();

	// 1. Canonical shapes/methods with no generated ownership row. The
	//    generated MainThreadMethodRows inventory contains only shapes with
	//    methods, so canonical zero-method shapes are skipped here.
	for (Shape, Methods) in &Canonical.Shapes {
		if Methods.is_empty() {
			continue;
		}

		match Context.Shapes.get(Shape) {
			None => {
				Problems.push(format!(
					"unclassified shape {Shape}: no MainThreadMethodRows row"
				))
			},

			Some(Owned) => {
				for Method in Methods {
					if !Owned.contains(Method) {
						Problems.push(format!(
							"unclassified method {Shape}/{Method}: no MainThreadMethodRows row"
						));
					}
				}
			},
		}
	}

	// 2. Generated ownership rows absent from canonical facts.
	for (Shape, Methods) in &Context.Shapes {
		match Canonical.Shapes.get(Shape) {
			None => {
				Problems.push(format!(
					"stale MainThreadMethodRows shape {Shape}: not in the typed protocol rows"
				))
			},

			Some(Canonical_Methods) => {
				for Method in Methods {
					if !Canonical_Methods.contains(Method) {
						Problems.push(format!(
							"stale MainThreadMethodRows method {Shape}/{Method}: not in the typed protocol rows"
						));
					}
				}
			},
		}
	}

	// 3. Generated table rows are either canonical facts or explicit legacy
	//    rows; every canonical method must have an explicit generated row.
	let Explicit:BBTreeSet<String> =
		Table.Entry.iter().map(|Each| Each.Key.clone()).collect();

	for Entry in &Table.Entry {
		if Canonical
			.Shapes
			.get(&Entry.Shape)
			.map(|Methods| Methods.contains(&Entry.Method))
			.unwrap_or(false)
		{
			if Table.Legacy.contains_key(&Entry.Key) {
				Problems.push(format!(
					"stale legacy MainThreadProtocol row {}: the method is now declared in the typed protocol rows; remove it from the legacy policy",

					Entry.Key
				));
			}

			continue;
		}

		match Table.Legacy.get(&Entry.Key) {
			Some(Wire) if *Wire == Entry.Wire => {},

			Some(Wire) => Problems.push(format!(
				"legacy MainThreadProtocol row {}: wire {} disagrees with MainThreadLegacyWireRows {Wire}",

				Entry.Key, Entry.Wire
			)),

			None => Problems.push(format!(
				"stale MainThreadProtocol row {}: {} is not in the typed protocol rows and is not an explicit MainThreadLegacyWireRows row",

				Entry.Key,

				if Canonical.Shapes.contains_key(&Entry.Shape) {
					"method"
				} else {
					"shape"
				}
			)),
		}
	}

	for (Key, Wire) in &Table.Legacy {
		match Table.Entry.iter().find(|Each| Each.Key == *Key) {
			None => Problems.push(format!(
				"stale MainThreadLegacyWireRows row {Key}: no MainThreadMethodTable row"
			)),

			Some(Entry) if Entry.Wire != *Wire => Problems.push(format!(
				"legacy wire mismatch {Key}: MainThreadLegacyWireRows {Wire}, MainThreadMethodTable {}",

				Entry.Wire
			)),

			Some(_) => {},
		}
	}

	for (Shape, Methods) in &Canonical.Shapes {
		for Method in Methods {
			let Key = format!("{Shape}/{Method}");

			if !Explicit.contains(&Key) {
				Problems.push(format!(
					"unclassified method {Key}: no MainThreadProtocol row"
				));
			}
		}
	}

	// 4. SCMSurfaces must name canonical shapes.
	for Shape in &Table.SCMSurfaces {
		if !Canonical.Shapes.contains_key(Shape) {
			Problems.push(format!(
				"stale SCMSurfaces shape {Shape}: not in the typed protocol rows"
			));
		}
	}

	// 5. Stripped names shared by several shapes need an explicit row per shape
	//    or AmbiguousNames.
	let mut Stripped:BBTreeMap<String, BBTreeSet<String>> = BBTreeMap::new();

	for (Shape, Methods) in &Canonical.Shapes {
		for Method in Methods {
			Stripped
				.entry(Method.strip_prefix('$').unwrap_or(Method).to_string())
				.or_default()
				.insert(Shape.clone());
		}
	}

	let mut Uncovered:Vec<String> = Vec::new();

	let mut Ambiguous_Names:Vec<String> = Vec::new();

	for (Bare, Shapes) in &Stripped {
		if Shapes.len() < 2 {
			continue;
		}

		Ambiguous_Names.push(Bare.clone());

		if Table.Ambiguous.contains(Bare) {
			continue;
		}

		for Shape in Shapes {
			let Method = format!("${Bare}");

			if !Explicit.contains(&format!("{Shape}/{Method}")) {
				Uncovered.push(format!("{Shape}/{Method}"));
			}
		}
	}

	if !Uncovered.is_empty() {
		Problems.push(format!(
			"unclassified ambiguous methods (shared stripped name, no explicit MainThreadMethodTable row, not in MainThreadAmbiguousNames): {}",

			Uncovered.join(", ")
		));
	}

	if Problems.is_empty() {
		Out.Pass(
			"relay-facts",

			&format!(
				"{} canonical shapes / {} methods match the generated MainThreadProtocol inventory ({} shapes with methods, {} method rows); {} MainThreadMethodTable rows ({} explicit legacy), {} SCMSurfaces and {} ambiguous names resolve",

				Canonical.Shapes.len(),

				Canonical.Shapes.values().map(|Methods| Methods.len()).sum::<usize>(),

				Context.Shapes.len(),

				Context.Methods,

				Table.Entry.len(),

				Table.Legacy.len(),

				Table.SCMSurfaces.len(),

				Table.Ambiguous.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("relay-facts", Problem);
		}
	}

	let mut Stale_Ambiguous:Vec<String> = Table
		.Ambiguous
		.iter()
		.filter(|Bare| !Ambiguous_Names.contains(Bare))
		.cloned()
		.collect();

	Stale_Ambiguous.sort();

	if !Stale_Ambiguous.is_empty() {
		Out.Info(
			"ambiguous-names-fallback",

			&format!(
				"MainThreadAmbiguousNames entries not shared by two canonical shapes (retained as explicit fallback policy for undeclared methods; every canonical method has an explicit generated row): {}",

				Stale_Ambiguous.join(", ")
			),
		);
	}
}

/// Parse one generated DispatchGraph swallow row into `(pattern, action, redirect)`.
fn Swallow_Graph_Row(
	Pattern:String,

	Label:&str,
) -> Option<(String, String, String)> {
	let (Action, Redirect) = match Label.split_once(':') {
		Some(("SWALLOW", Owner)) => (String::from("SWALLOW"), Owner.to_string()),

		Some(("DISCARD", _)) => (String::from("DISCARD"), String::from("None")),

		_ => return None,
	};

	Some((Pattern, Action, Redirect))
}

/// Parse generated DispatchGraph swallow policy rows from compact or legacy text.
fn Read_Dispatch_Graph_Swallow_Rows(Graph_Text:&str) -> Vec<(String, String, String)> {
	// Generated DispatchGraph policy rows: (pattern, action, redirectTo).
	let mut Graph_Rows:Vec<(String, String, String)> = Vec::new();

	// Compact projection: resolve row indices through the shared string pool.
	let Graph_Strings:Vec<String> = Read_Between(
		&Graph_Text,
		"const DispatchGraphStrings: readonly string[] = [",
		"];",
	)
	.map(|Block| Read_Quoted(&Block))
	.unwrap_or_default();

	if let Some(Rows) = Read_Between(
		&Graph_Text,
		"const DispatchGraphRowValues: readonly DispatchGraphRowValues[] = [",
		"];",
	) {
		for Line in Rows.lines() {
			let Trimmed = Line.trim();

			if Trimmed.is_empty() {
				continue;
			}

			let Some(Inner) = Trimmed
				.strip_prefix('[')
				.and_then(|Each| Each.strip_suffix("],"))
			else {
				continue;
			};

			let mut Tokens:Vec<String> = Vec::new();

			let mut Current = String::new();

			let mut Depth:usize = 0;

			for Character in Inner.chars() {
				match Character {
					'[' => {
						Depth += 1;

						Current.push(Character);
					},

					']' => {
						Depth = Depth.saturating_sub(1);

						Current.push(Character);
					},

					',' if Depth == 0 => {
						Tokens.push(Current.trim().to_string());

						Current.clear();
					},

					_ => Current.push(Character),
				}
			}

			if !Current.trim().is_empty() {
				Tokens.push(Current.trim().to_string());
			}

			if Tokens.len() != 10 {
				continue;
			}

			let (Ok(Key), Ok(Method), Ok(Swallow)) = (
				Tokens[0].parse::<usize>(),
				Tokens[2].parse::<usize>(),
				Tokens[8].parse::<usize>(),
			) else {
				continue;
			};

			if Key >= Graph_Strings.len()
				|| Method >= Graph_Strings.len()
				|| Swallow >= Graph_Strings.len()
				|| !Graph_Strings[Key].starts_with("Swallow/")
			{
				continue;
			}

			if let Some(Row) = Swallow_Graph_Row(
				Graph_Strings[Method].clone(),
				&Graph_Strings[Swallow],
			) {
				Graph_Rows.push(Row);
			}
		}
	}

	for Line in Graph_Text.lines() {
		let Trimmed = Line.trim().trim_end_matches(',');

		let (Pattern, Label) = if Trimmed.starts_with("{\"Key\":\"Swallow/") {
			let (Some(Pattern), Some(Label)) = (
				Read_Between(Trimmed, "\"Method\":\"", "\""),
				Read_Between(Trimmed, "\"Swallow\":\"", "\""),
			) else {
				continue;
			};

			(Pattern.to_string(), Label.to_string())
		} else if Trimmed.starts_with("[\"Swallow/") {
			let Ok(Value) = serde_json::from_str::<serde_json::Value>(Trimmed)
			else {
				continue;
			};

			let Some(Items) = Value.as_array() else {
				continue;
			};

			let (Some(Key), Some(Method), Some(Swallow)) = (
				Items.first().and_then(serde_json::Value::as_str),
				Items.get(2).and_then(serde_json::Value::as_str),
				Items.get(8).and_then(serde_json::Value::as_str),
			) else {
				continue;
			};

			if !Key.starts_with("Swallow/") {
				continue;
			}

			(Method.to_string(), Swallow.to_string())
		} else {
			continue;
		};

		if let Some(Row) = Swallow_Graph_Row(Pattern, &Label) {
			Graph_Rows.push(Row);
		}
	}

	Graph_Rows
}

/// declaration.
fn Check_Swallow(Root:&std::path::Path, Out:&mut Report::Report) {
	let Common_Path = Root.join(
		"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs",
	);

	let Graph_Path =
		Root.join("Element/Wind/Source/Transport/Generated/DispatchGraph.ts");

	let (Common_Text, Graph_Text) =
		match (Read_Text(&Common_Path), Read_Text(&Graph_Path)) {
			(Ok(Common), Ok(Graph)) => (Common, Graph),

			(Err(Why), _) | (_, Err(Why)) => {
				Out.Error("swallow-map", &Why);

				return;
			},
		};

	// Common rows: (Channel, Kind, Owner).
	let Common_Tail =
		Common_Text.split("pub const Const").nth(1).unwrap_or(&Common_Text);

	let Common_Values = Read_Quoted(Common_Tail);

	let mut Common_Rows:Vec<(String, String, String)> = Vec::new();

	for Chunk in Common_Values.chunks(3) {
		if let [Channel, Kind, Owner] = Chunk {
			Common_Rows.push((Channel.clone(), Kind.clone(), Owner.clone()));
		}
	}

	let Graph_Rows:Vec<(String, String, String)> =
		Read_Dispatch_Graph_Swallow_Rows(&Graph_Text);

	let mut Problems:Vec<String> = Vec::new();

	// Generated DispatchGraph policy rows must equal the projection of Common
	// rows; both the Wind and Mountain SwallowMap consumers read them.
	let Expected_Wind:Vec<(String, String, String)> = Common_Rows
		.iter()
		.map(|(Channel, Kind, Owner)| {
			let Action = if Kind == "Discard" { "DISCARD" } else { "SWALLOW" };

			let Redirect =
				if Kind == "Discard" { "None" } else { Owner.as_str() };

			(Channel.clone(), Action.to_string(), Redirect.to_string())
		})
		.collect();

	let Wind_Set:BBTreeSet<(String, String, String)> =
		Graph_Rows.iter().cloned().collect();

	let Expected_Set:BBTreeSet<(String, String, String)> =
		Expected_Wind.iter().cloned().collect();

	for Missing in Expected_Set.difference(&Wind_Set) {
		Problems.push(format!(
			"stale DispatchGraph swallow policy: missing {} -> {}/{}",
			Missing.0, Missing.1, Missing.2
		));
	}

	for Extra in Wind_Set.difference(&Expected_Set) {
		Problems.push(format!(
			"stale DispatchGraph swallow policy: extra {} -> {}/{}",
			Extra.0, Extra.1, Extra.2
		));
	}

	if Problems.is_empty() {
		Out.Pass(
			"swallow-map",

			&format!(
				"DispatchGraph swallow policy matches all {} declared Common Route::Swallow rows",

				Common_Rows.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("swallow-map", Problem);
		}
	}

	// Common rows Mountain's Rust shim omits (prefix rules cover their family).
	let mut Uncovered:Vec<String> = Common_Rows
		.iter()
		.filter(|(Channel, ..)| {
			!Graph_Rows
				.iter()
				.any(|(Pattern, ..)| Channel.starts_with(Pattern.as_str()))
		})
		.map(|(Channel, Kind, Owner)| format!("{Channel} ({Kind}/{Owner})"))
		.collect();

	Uncovered.sort();

	if !Uncovered.is_empty() {
		Out.Warn(
			"swallow-map-divergence",

			&format!(
				"Common Route::Swallow rows not covered by the generated DispatchGraph policy: {}",

				Uncovered.join(", ")
			),
		);
	}
}

/// Validate generated Mountain effect claims and the pinned count against
/// the typed `Store::Upstream::EffectClaim` rows.
fn Check_Effect_Claims(Root:&std::path::Path, Out:&mut Report::Report) {
	let Fact_Path = Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Generated_Path = Root
		.join("Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs");

	let Pin_Path = Root.join(
		"Element/Maintain/DeriveTransport/Source/Transport/Policy/Pin/EffectClaimCount.rs",
	);

	let (Generated_Text, Pin_Text) =
		match (Read_Text(&Generated_Path), Read_Text(&Pin_Path)) {
			(Ok(Generated), Ok(Pin)) => (Generated, Pin),

			(Err(Why), _) | (_, Err(Why)) => {
				Out.Error("effect-claims", &Why);

				return;
			},
		};

	let Fact:Vec<Store::Upstream::EffectClaim::Type> =
		match Store::Upstream::EffectClaim::Read(&Fact_Path) {
			Ok(Rows) => Rows,

			Err(Why) => {
				Out.Error(
					"effect-claims",
					&format!("Target/Knowledge.redb: {Why}"),
				);

				return;
			},
		};

	let Fact_Rows:Vec<(String, String, String)> = Fact
		.into_iter()
		.map(|Row| (Row.Domain, Row.Method, Row.Kind))
		.collect();

	let mut Problems:Vec<String> = Vec::new();

	let Generated_Rows = match Read_Effect_Claims_Rows(&Generated_Text) {
		Some(Rows) => Rows,

		None => {
			Problems.push(String::from(
				"EffectClaims.rs compact STRINGS/ROW_DOMAIN/ROW_METHOD/ROW_KIND tables are missing or malformed",
			));

			Vec::new()
		},
	};

	if Fact_Rows.len() != Generated_Rows.len() {
		Problems.push(format!(
			"EffectClaims.rs has {} rows; the EffectClaim table has {} rows",
			Generated_Rows.len(),
			Fact_Rows.len()
		));
	}

	for (Index, (Generated, Fact)) in
		Generated_Rows.iter().zip(Fact_Rows.iter()).enumerate()
	{
		if Generated != Fact {
			Problems.push(format!(
				"EffectClaims.rs row {Index}: generated {}/{}/{}, fact {}/{}/{}",
				Generated.0, Generated.1, Generated.2, Fact.0, Fact.1, Fact.2
			));

			if Problems.len() > 12 {
				break;
			}
		}
	}

	match Read_Between(&Pin_Text, "pub const Const:usize = ", ";")
		.and_then(|Value| Value.trim().parse::<usize>().ok())
	{
		Some(Value) if Value == Fact_Rows.len() => {},

		Some(Value) => {
			Problems.push(format!(
				"EffectClaimCount pin is {Value}; the EffectClaim table has {} rows",
				Fact_Rows.len()
			))
		},

		None => {
			Problems
				.push("EffectClaimCount pin is not a usize literal".to_string())
		},
	}

	if Problems.is_empty() {
		Out.Pass(
			"effect-claims",

			&format!(
				"generated EffectClaims.rs and EffectClaimCount pin match all {} EffectClaim rows",

				Fact_Rows.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("effect-claims", Problem);
		}
	}
}

/// Validate generated asset tables against their facts. The compact
/// `Themes.ts` rows and compact `Asset/Tables.rs` MIME columns are resolved
/// through their shared string pools.
fn Check_Asset_Tables(Root:&std::path::Path, Out:&mut Report::Report) {
	let Store_Path =
		Root.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Themes_Path = Root.join("Element/Sky/Source/Generated/Asset/Themes.ts");

	let MIME_Source_Path =
		Root.join("Substrate/Hosted/Source/MIME/FromExtension.rs");

	let Tables_Path =
		Root.join("Element/Mountain/Configuration/Generated/Asset/Tables.rs");

	let (Themes_Text, MIME_Text, Tables_Text) = match (
		Read_Text(&Themes_Path),
		Read_Text(&MIME_Source_Path),
		Read_Text(&Tables_Path),
	) {
		(Ok(B), Ok(C), Ok(D)) => (B, C, D),

		(Err(Why), ..) | (_, Err(Why), _) | (_, _, Err(Why)) => {
			Out.Error("asset-tables", &Why);

			return;
		},
	};

	let mut Problems:Vec<String> = Vec::new();

	let Contributions = match Store::Upstream::Contribution::Read(&Store_Path) {
		Ok(Fact) => Fact,

		Err(Why) => {
			Out.Error("asset-tables", &format!("contributions store: {Why}"));

			return;
		},
	};

	let mut Fact_Themes:BBTreeSet<String> = BBTreeSet::new();

	for Extension in &Contributions.Extensions {
		for Theme in &Extension.Themes {
			Fact_Themes.insert(format!(
				"{}|{}|{}|{}|{}",
				Extension.ID, Theme.ID, Theme.Path, Theme.Kind, Theme.UITheme
			));
		}
	}

	let mut Generated_Themes:BBTreeSet<String> = BBTreeSet::new();

	let Theme_Strings:Vec<String> = Read_Between(
		&Themes_Text,
		"const ThemeStrings: readonly string[] = [",
		"];",
	)
	.map(|Block| Read_Quoted(&Block))
	.unwrap_or_default();

	let mut Themes_Malformed = Theme_Strings.is_empty();

	match Read_Between(
		&Themes_Text,
		"const ThemeRowValues: readonly ThemeRowValues[] = [",
		"];",
	) {
		Some(Rows) => {
			for Line in Rows.lines() {
				let Trimmed = Line.trim();

				if Trimmed.is_empty() {
					continue;
				}

				let Some(Inner) = Trimmed
					.strip_prefix('[')
					.and_then(|Each| Each.strip_suffix("],"))
				else {
					Themes_Malformed = true;

					continue;
				};

				let Indices:Vec<usize> = Inner
					.split(',')
					.map(|Each| Each.trim().parse::<usize>().ok())
					.collect::<Option<Vec<usize>>>()
					.unwrap_or_default();

				if Indices.len() != 10
					|| Indices
						.iter()
						.any(|Each| *Each >= Theme_Strings.len())
				{
					Themes_Malformed = true;

					continue;
				}

				Generated_Themes.insert(format!(
					"{}|{}|{}|{}|{}",
					Theme_Strings[Indices[0]],
					Theme_Strings[Indices[5]],
					Theme_Strings[Indices[8]],
					Theme_Strings[Indices[4]],
					Theme_Strings[Indices[9]]
				));
			}
		},

		None => {
			Themes_Malformed = true;
		},
	}

	if Themes_Malformed {
		Problems.push(String::from(
			"Themes.ts compact ThemeStrings/ThemeRowValues tables are missing or malformed",
		));
	}

	for Missing in Fact_Themes.difference(&Generated_Themes) {
		Problems.push(format!("Themes.ts missing fact theme row {Missing}"));
	}

	for Extra in Generated_Themes.difference(&Fact_Themes) {
		Problems.push(format!("Themes.ts stale theme row {Extra}"));
	}

	let MIME_Values = Read_Quoted(
		MIME_Text.split("pub const ROWS").nth(1).unwrap_or(&MIME_Text),
	);

	let mut Source_MIME:BBTreeSet<(String, String)> = BBTreeSet::new();

	for Chunk in MIME_Values.chunks(2) {
		if let [Extension, Media_Type] = Chunk {
			Source_MIME.insert((Extension.clone(), Media_Type.clone()));
		}
	}

	let Generated_MIME_Rows = match Read_Asset_Table_MIME_Rows(&Tables_Text) {
		Some(Rows) => Rows,

		None => {
			Problems.push(String::from(
				"Asset/Tables.rs compact STRINGS/MIME_COLUMNS tables are missing or malformed",
			));

			Vec::new()
		},
	};

	let Generated_MIME:BBTreeSet<(String, String)> =
		Generated_MIME_Rows.into_iter().collect();

	for Missing in Source_MIME.difference(&Generated_MIME) {
		Problems.push(format!(
			"Asset/Tables.rs missing MIME row {} -> {}",
			Missing.0, Missing.1
		));
	}

	for Extra in Generated_MIME.difference(&Source_MIME) {
		Problems.push(format!(
			"Asset/Tables.rs stale MIME row {} -> {}",
			Extra.0, Extra.1
		));
	}

	if Problems.is_empty() {
		Out.Pass(
			"asset-tables",

			&format!(
				"Asset/Tables.rs matches {} MIME rows and Themes.ts matches {} contribution theme rows",

				Source_MIME.len(),

				Fact_Themes.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("asset-tables", Problem);
		}
	}
}

/// Read the `(domain, method, kind)` rows from the compact generated
/// `EffectClaims.rs` `STRINGS` pool and numeric `ROW_*` columns.
fn Read_Effect_Claims_Rows(Text:&str) -> Option<Vec<(String, String, String)>> {
	let Strings_Block =
		Read_Between(Text, "const STRINGS: &[&str] = &[", "];")?;

	let Domain_Block =
		Read_Between(Text, "const ROW_DOMAIN: &[u16] = &[", "];")?;

	let Method_Block =
		Read_Between(Text, "const ROW_METHOD: &[u16] = &[", "];")?;

	let Kind_Block = Read_Between(Text, "const ROW_KIND: &[u16] = &[", "];")?;

	let Strings = Read_Quoted(&Strings_Block);

	if Strings.is_empty() {
		return None;
	}

	let Indices = |Block:&str| -> Option<Vec<usize>> {
		Block
			.split(',')
			.map(str::trim)
			.filter(|Each| !Each.is_empty())
			.map(|Each| Each.parse::<usize>().ok())
			.collect()
	};

	let Domains = Indices(&Domain_Block)?;

	let Methods = Indices(&Method_Block)?;

	let Kinds = Indices(&Kind_Block)?;

	if Domains.is_empty()
		|| Domains.len() != Methods.len()
		|| Methods.len() != Kinds.len()
	{
		return None;
	}

	let mut Out:Vec<(String, String, String)> = Vec::with_capacity(Domains.len());

	for Index in 0..Domains.len() {
		Out.push((
			Strings.get(Domains[Index])?.clone(),
			Strings.get(Methods[Index])?.clone(),
			Strings.get(Kinds[Index])?.clone(),
		));
	}

	Some(Out)
}

/// Read the MIME `(Extension, MediaType)` rows from the compact or legacy
/// generated `Asset/Tables.rs` table.
fn Read_Asset_Table_MIME_Rows(Text:&str) -> Option<Vec<(String, String)>> {
	if Text.contains("const MIME_COLUMNS:") {
		let Strings_Block = Read_Between(Text, "const STRINGS:&[&str] = &[", "];")?;

		let Columns_Block = Read_Between(
			Text,
			"const MIME_COLUMNS:&[(u16, u16, u16, bool, bool)] = &[",
			"];",
		)?;

		let Strings = Read_Quoted(&Strings_Block);

		let mut Out:Vec<(String, String)> = Vec::new();

		for Line in Columns_Block.lines() {
			let Trimmed = Line.trim();

			if Trimmed.is_empty() {
				continue;
			}

			let Inner = Trimmed
				.strip_prefix('(')
				.and_then(|Each| Each.strip_suffix("),"))?;

			let Fields:Vec<&str> = Inner.split(',').map(str::trim).collect();

			if Fields.len() != 5
				|| (Fields[3] != "true" && Fields[3] != "false")
				|| (Fields[4] != "true" && Fields[4] != "false")
			{
				return None;
			}

			let Extension = Strings.get(Fields[0].parse::<usize>().ok()?)?.clone();

			let Media_Type = Strings.get(Fields[1].parse::<usize>().ok()?)?.clone();

			Out.push((Extension, Media_Type));
		}

		return Some(Out);
	}

	let mut Out:Vec<(String, String)> = Vec::new();

	for Line in Text.lines() {
		let Trimmed = Line.trim();

		if !Trimmed.starts_with("MIMERow {") {
			continue;
		}

		if let [Extension, Media_Type, _Bare] = Read_Quoted(Trimmed).as_slice()
		{
			Out.push((Extension.clone(), Media_Type.clone()));
		}
	}

	Some(Out)
}

/// Compare hand-written directory fences with the shared `Runtime/Walk/Skip`
/// owner.
fn Check_Directory_Fence(Root:&std::path::Path, Out:&mut Report::Report) {
	let Shared_Directory =
		Root.join("Element/Maintain/Runtime/Source/Runtime/Walk/Skip");

	let mut Shared:BBTreeSet<String> = BBTreeSet::new();

	for Leaf in ["Build.rs", "Dependency.rs", "Generated.rs", "Cache.rs"] {
		match Read_Text(&Shared_Directory.join(Leaf)) {
			Ok(Text) => {
				for Name in Read_Quoted(&Text) {
					Shared.insert(Name);
				}
			},

			Err(Why) => {
				Out.Error(
					"directory-fence",
					&format!("Runtime/Walk/Skip/{Leaf}: {Why}"),
				);

				return;
			},
		}
	}

	for (Label, Relative) in {
		let Eliminated:[(&str, &str); 3] = [
			(
				"Gate/Shell/Skip.rs",
				"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
			),
			(
				"Launch/Watcher/Skip.rs",
				"Element/Maintain/RunWatcher/Source/Skip.rs",
			),
			(
				"Exchange/Atlas/Skip.rs",
				"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
			),
		];

		Eliminated
	} {
		let Text = match Read_Text(&Root.join(Relative)) {
			Ok(Text) => Text,

			Err(Why) => {
				Out.Warn("directory-fence", &format!("{Label}: {Why}"));

				continue;
			},
		};

		let Names:BBTreeSet<String> =
			Read_Quoted(if Text.contains("matches!(") {
				Text.split("matches!(").nth(1).unwrap_or(&Text)
			} else {
				Text.split("const Const").nth(1).unwrap_or(&Text)
			})
			.into_iter()
			.collect();

		let Missing:Vec<String> = Shared.difference(&Names).cloned().collect();

		let Extra:Vec<String> = Names.difference(&Shared).cloned().collect();

		if !Missing.is_empty() || !Extra.is_empty() {
			Out.Warn(
				"directory-fence",
				&format!(
					"{Label} drifts from Runtime/Walk/Skip: missing [{}]; extra [{}]",
					Missing.join(", "),
					Extra.join(", ")
				),
			);
		}
	}

	Out.Pass(
		"directory-fence-shared",
		&format!(
			"shared Runtime/Walk/Skip fence lists {} directory names",
			Shared.len()
		),
	);
}

/// Return the text between two delimiters, if both exist in order.
fn Read_Between(Text:&str, Start:&str, End:&str) -> Option<String> {
	let From = Text.find(Start)? + Start.len();

	let Rest = &Text[From..];

	let To = Rest.find(End)?;

	Some(Rest[..To].to_string())
}

/// Return every double-quoted string literal in `Text`, honouring backslash
/// escapes.
fn Read_Quoted(Text:&str) -> Vec<String> {
	let mut Out = Vec::new();

	let mut Characters = Text.chars();

	while let Some(Character) = Characters.next() {
		if Character != '"' {
			continue;
		}

		let mut Value = String::new();

		let mut Escaped = false;

		for Next in Characters.by_ref() {
			if Escaped {
				Value.push(Next);

				Escaped = false;
			} else if Next == '\\' {
				Escaped = true;
			} else if Next == '"' {
				break;
			} else {
				Value.push(Next);
			}
		}

		Out.push(Value);
	}

	Out
}

#[cfg(test)]
mod Test {
	use super::{
		Read_Asset_Table_MIME_Rows, Read_Dispatch_Graph_Swallow_Rows,
		Read_Effect_Claims_Rows,
	};

	#[test]
	fn Reads_Compact_And_Legacy_Dispatch_Graph_Swallow_Rows() {
		let Compact = "const DispatchGraphStrings: readonly string[] = [\n\t\"\",\n\t\"Swallow/statusbar:set\",\n\t\"statusbar:set\",\n\t\"SWALLOW:Wind\",\n\t\"Swallow/telemetry:*\",\n\t\"telemetry:*\",\n\t\"DISCARD:Wind\",\n];\n\nconst DispatchGraphRowValues: readonly DispatchGraphRowValues[] = [\n\t[1, 0, 2, [0], 0, 0, 0, 0, 3, 0],\n\t[4, 0, 5, [0], 0, 0, 0, 0, 6, 0],\n];\n";

		assert_eq!(
			Read_Dispatch_Graph_Swallow_Rows(Compact),
			vec![
				(
					String::from("statusbar:set"),
					String::from("SWALLOW"),
					String::from("Wind")
				),
				(
					String::from("telemetry:*"),
					String::from("DISCARD"),
					String::from("None")
				)
			]
		);

		let Legacy = "export const Rows = [\n\t{\"Key\":\"Swallow/statusbar:set\",\"Method\":\"statusbar:set\",\"Swallow\":\"SWALLOW:Wind\"},\n];\n";

		assert_eq!(
			Read_Dispatch_Graph_Swallow_Rows(Legacy),
			vec![(
				String::from("statusbar:set"),
				String::from("SWALLOW"),
				String::from("Wind")
			)]
		);
	}
	
	#[test]
	fn Reads_Compact_And_Legacy_Asset_Table_MIME_Rows() {
		let Compact = "const STRINGS:&[&str] = &[\n\t\"js\",\n\t\"application/javascript; charset=utf-8\",\n\t\"application/javascript\",\n\t\"css\",\n\t\"text/css; charset=utf-8\",\n\t\"text/css\",\n];\n\nconst MIME_COLUMNS:&[(u16, u16, u16, bool, bool)] = &[\n\t(0, 1, 2, true, true),\n\t(3, 4, 5, true, true),\n];\n";

		assert_eq!(
			Read_Asset_Table_MIME_Rows(Compact),
			Some(vec![
				(
					String::from("js"),
					String::from("application/javascript; charset=utf-8")
				),
				(
					String::from("css"),
					String::from("text/css; charset=utf-8")
				)
			])
		);

		let Legacy = "pub const MIME_ROWS:&[MIMERow] = &[\n\tMIMERow { Extension:\"js\", MediaType:\"application/javascript; charset=utf-8\", Bare:\"application/javascript\", Cacheable:true, AssetRequest:true },\n];\n";

		assert_eq!(
			Read_Asset_Table_MIME_Rows(Legacy),
			Some(vec![(
				String::from("js"),
				String::from("application/javascript; charset=utf-8")
			)])
		);

		let Malformed = "const STRINGS:&[&str] = &[\n\t\"js\",\n];\n\nconst MIME_COLUMNS:&[(u16, u16, u16, bool, bool)] = &[\n\t(0, 9, 0, true, true),\n];\n";

		assert_eq!(Read_Asset_Table_MIME_Rows(Malformed), None);
	}

	#[test]
	fn Reads_Compact_Effect_Claims_Rows() {
		let Compact = "const STRINGS: &[&str] = &[\n    \"Auth\",\n    \"get\",\n    \"Exact\",\n];\n\nconst ROW_DOMAIN: &[u16] = &[\n    0,\n];\n\nconst ROW_METHOD: &[u16] = &[\n    1,\n];\n\nconst ROW_KIND: &[u16] = &[\n    2,\n];\n";

		assert_eq!(
			Read_Effect_Claims_Rows(Compact),
			Some(vec![(
				String::from("Auth"),
				String::from("get"),
				String::from("Exact")
			)])
		);

		let Malformed = "const STRINGS: &[&str] = &[\n    \"Auth\",\n];\n\nconst ROW_DOMAIN: &[u16] = &[\n    0,\n];\n\nconst ROW_METHOD: &[u16] = &[\n    5,\n];\n\nconst ROW_KIND: &[u16] = &[\n    0,\n];\n";

		assert_eq!(Read_Effect_Claims_Rows(Malformed), None);

		let Missing = "pub const Rows: &[(&str, &str, &str)] = &[];\n";

		assert_eq!(Read_Effect_Claims_Rows(Missing), None);
	}
}


use bbtree::unsync::{BBTreeMap, BBTreeSet};

use ::ValidateModel::{Options, Report, Repository::Read_Text};
