//! # Validate::Check::Inventory_Drift: hand-maintained inventories against canonical facts
//!
//! ## Contract
//!
//! - `Run(Options) -> Report`: read-only drift gate for first-party tables that
//!   restate canonical facts:
//!   - `relay-facts`: generated `MainThreadProtocol.ts` rows
//!     (`MainThreadMethodTable`, `MainThreadLegacyWireRows`,
//!     `MainThreadSCMSurfaces` and `MainThreadAmbiguousNames`) against
//!     `Element/Rest/Generated/Fact/vscode-protocol.json` and the generated
//!     `MainThreadProtocol.ts` inventory (`MainThreadMethodRows`); every
//!     canonical shape/method with methods must have an ownership row and an
//!     explicit generated wire row, every non-canonical table row must be an
//!     explicit generated legacy row, and every stripped name shared by several
//!     shapes must be classified by an explicit row or
//!     `MainThreadAmbiguousNames`.
//!   - `renderer-owned`: every `RendererOwnedShapes.ts` surface must name a
//!     canonical `MainThread*Shape`.
//!   - `scm-history`: every `SCMHistoryMethodTable.ts` payload decoder's
//!     derived `scm.<bare>` wire/proxy pair must match a generated reverse
//!     route fact with shape `ExtHostSCM`, kind `Request` and proxy `$<bare>`.
//!   - `swallow-map`: every Mountain `SwallowMap/Rules.rs` rule must name a row
//!     of Common's single `Route::Swallow` declaration with a compatible
//!     action; the generated Wind `SwallowRules.ts` must equal the projection
//!     of that declaration; Common rows absent from Mountain's Rust shim are
//!     reported as warnings unless a typed `MountainException.rs` `Omit`
//!     exception declares the omission.
//!   - `effect-claims`: generated Mountain `EffectClaims.rs` rows and the
//!     `EffectClaimCount` pin must equal `effectClaims.json`.
//!   - `asset-tables`: generated `Asset/Tables.rs` MIME rows must equal
//!     `Substrate/Hosted/Source/MIME/FromExtension.rs` `ROWS`, and generated
//!     `Sky/Source/Generated/Asset/Themes.ts` rows must equal the theme
//!     contributions in `contributions.json`.
//!   - `directory-fence`: hand-written directory skip lists are compared with
//!     the shared `Runtime/Walk/Skip` fence; drift is a warning so the
//!     duplicate lists can be retired in favour of the shared owner.
//! - `MUST` be read-only and reuse the existing OXC table readers
//!   (`Derive::Relay::Record::Table::Fn::Fn`,
//!   `Derive::Relay::Source::MainContext::Fn::Fn`) and `Validate::Repository`
//!   readers; never write or regenerate facts.
//! - Unclassified canonical surfaces and stale table rows are `Error` rows;
//!   redundant allowlist entries and duplicate directory fences are `Warning`
//!   rows. The process fails when any `Error` remains.
//!
//! ## Limits
//!
//! - `schemas.json` is not parsed whole (105 MB); SCM history proxies are
//!   checked against the generated reverse route facts derived from it.
//! - Generated table digests are not recomputed; row sets are compared.
//! - The handler helper allowlist `Derive::Handler::Extract::Contract::Skip` is
//!   an authored decomposition list, not a fact projection, and is not
//!   classified here.

/// Run every inventory drift check.
pub fn Run(Options:&Options::Struct) -> Report::Report {
	let Root = Options.Root_Path();

	let mut Out = Report::Report::New("inventory-drift");

	let Facts_Path =
		Root.join("Element/Rest/Generated/Fact/vscode-protocol.json");

	let Facts = match Read_JSON(&Facts_Path) {
		Ok(Value) => Value,

		Err(Why) => {
			Out.Error("relay-facts", &format!("vscode-protocol.json: {Why}"));

			serde_json::Value::Null
		},
	};

	let Canonical = Read_Canonical(&Facts);

	if !Canonical.Shapes.is_empty() {
		Check_Relay(&Root, &Canonical, &mut Out);

		Check_Renderer_Owned(&Root, &Canonical, &mut Out);
	}

	Check_SCM_History(&Root, &mut Out);

	Check_Swallow(&Root, &mut Out);

	Check_Effect_Claims(&Root, &mut Out);

	Check_Asset_Tables(&Root, &mut Out);

	Check_Directory_Fence(&Root, &mut Out);

	Out
}

/// Canonical MainThread shapes and their methods from Rest's protocol fact.
struct Canonical_Shape {
	Shapes:BTreeMap<String, BTreeSet<String>>,
}

/// Read `protocol.channels[].shape` and its `methods` keys.
fn Read_Canonical(Facts:&serde_json::Value) -> Canonical_Shape {
	let mut Shapes:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	if let Some(Channels) = Facts["protocol"]["channels"].as_object() {
		for Channel in Channels.values() {
			let Some(Shape) = Channel["shape"].as_str() else {
				continue;
			};

			let Set = Shapes.entry(Shape.to_string()).or_default();

			if let Some(Methods) = Channel["methods"].as_object() {
				for Method in Methods.keys() {
					Set.insert(Method.clone());
				}
			}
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

	let Table_Text = match Read_Text(&Table_Path) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("relay-facts", &format!("MainThreadProtocol.ts: {Why}"));

			return;
		},
	};

	let Table = match crate::Derive::Relay::Record::Table::Fn::Fn(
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

	let Context = match crate::Derive::Relay::Source::MainContext::Fn::Fn(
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
					"stale MainThreadMethodRows shape {Shape}: not in vscode-protocol.json"
				))
			},

			Some(Canonical_Methods) => {
				for Method in Methods {
					if !Canonical_Methods.contains(Method) {
						Problems.push(format!(
							"stale MainThreadMethodRows method {Shape}/{Method}: not in vscode-protocol.json"
						));
					}
				}
			},
		}
	}

	// 3. Generated table rows are either canonical facts or explicit legacy
	//    rows; every canonical method must have an explicit generated row.
	let Explicit:BTreeSet<String> =
		Table.Entry.iter().map(|Each| Each.Key.clone()).collect();

	for Entry in &Table.Entry {
		let Known = Canonical
			.Shapes
			.get(&Entry.Shape)
			.map(|Methods| Methods.contains(&Entry.Method))
			.unwrap_or(false);

		if Known {
			if Table.Legacy.contains_key(&Entry.Key) {
				Problems.push(format!(
					"stale legacy MainThreadProtocol row {}: the method is now declared in vscode-protocol.json; remove it from the legacy policy",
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
				"stale MainThreadProtocol row {}: {} is not in vscode-protocol.json and is not an explicit MainThreadLegacyWireRows row",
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
				"stale SCMSurfaces shape {Shape}: not in vscode-protocol.json"
			));
		}
	}

	// 5. Stripped names shared by several shapes need an explicit row per shape
	//    or AmbiguousNames.
	let mut Stripped:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for (Shape, Methods) in &Canonical.Shapes {
		for Method in Methods {
			let Bare = Method.strip_prefix('$').unwrap_or(Method);

			Stripped.entry(Bare.to_string()).or_default().insert(Shape.clone());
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

/// Validate `RendererOwnedShapes.ts` against canonical shapes.
fn Check_Renderer_Owned(
	Root:&std::path::Path,

	Canonical:&Canonical_Shape,

	Out:&mut Report::Report,
) {
	let Path = Root.join(
		"Element/Cocoon/Source/Protocol/MainContext/Value/RendererOwnedShapes.ts",
	);

	let Text = match Read_Text(&Path) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error(
				"renderer-owned",
				&format!("RendererOwnedShapes.ts: {Why}"),
			);

			return;
		},
	};

	let Values = Read_Quoted(&Text);

	let mut Problems:Vec<String> = Vec::new();

	for Value in &Values {
		let Some(Shape) = Value.strip_prefix("ExtHostRPC/") else {
			Problems.push(format!(
				"renderer-owned surface {Value}: not an ExtHostRPC/<Shape> identifier"
			));

			continue;
		};

		if !Canonical.Shapes.contains_key(Shape) {
			Problems.push(format!("stale RendererOwnedShapes entry {Value}: shape {Shape} is not in vscode-protocol.json"));
		}
	}

	if Problems.is_empty() {
		Out.Pass(
			"renderer-owned",
			&format!(
				"{} renderer-owned surface(s) resolve to canonical MainThread shapes",
				Values.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("renderer-owned", Problem);
		}
	}
}

/// Validate `SCMHistoryMethodTable.ts` against generated reverse route facts.
fn Check_SCM_History(Root:&std::path::Path, Out:&mut Report::Report) {
	let Table_Path =
		Root.join("Element/Cocoon/Source/Protocol/Reverse/SCM/History/Value/SCMHistoryMethodTable.ts");

	let Table_Text = match Read_Text(&Table_Path) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error(
				"scm-history",
				&format!("SCMHistoryMethodTable.ts: {Why}"),
			);

			return;
		},
	};

	let Policy_Path =
		Root.join("Element/Cocoon/Source/Protocol/Generated/ReversePolicy.ts");

	let Policy_Text = match Read_Text(&Policy_Path) {
		Ok(Text) => Text,

		Err(Why) => {
			Out.Error("scm-history", &format!("ReversePolicy.ts: {Why}"));

			return;
		},
	};

	let mut Routes:BTreeMap<String, (String, String, String)> = BTreeMap::new();

	let After_Facts = Policy_Text
		.split("export const RouteFacts")
		.nth(1)
		.unwrap_or(&Policy_Text);

	let Facts_Block =
		After_Facts.split("\nexport const ").next().unwrap_or(After_Facts);

	for Block in Facts_Block.split("\"Key\": \"").skip(1) {
		let Key = Block.split('"').next().unwrap_or("");

		let Kind =
			Read_Between(Block, "\"Kind\": \"", "\"").unwrap_or_default();

		let Shape =
			Read_Between(Block, "\"Shape\": \"", "\"").unwrap_or_default();

		let Proxy =
			Read_Between(Block, "\"Proxy\": \"", "\"").unwrap_or_default();

		if !Key.is_empty()
			&& !Kind.is_empty()
			&& !Shape.is_empty()
			&& !Proxy.is_empty()
		{
			Routes.insert(Key.to_string(), (Kind, Shape, Proxy));
		}
	}

	let mut Proxies:Vec<String> = Vec::new();

	for Line in Table_Text.lines() {
		let Trimmed = Line.trim();

		if !Trimmed.contains("(Payload, Method)") {
			continue;
		}

		let Some(Rest) = Trimmed.strip_prefix('$') else {
			continue;
		};

		let Some((Name, _)) = Rest.split_once(':') else {
			continue;
		};

		if Name.is_empty()
			|| !Name.chars().all(|Character| {
				Character.is_ascii_alphanumeric() || Character == '_'
			}) {
			continue;
		}

		Proxies.push(format!("${Name}"));
	}

	let mut Problems:Vec<String> = Vec::new();

	if Proxies.is_empty() {
		Problems.push(format!(
			"SCMHistoryMethodTable.ts: no `(Payload, Method)` payload decoders found"
		));
	}

	for Proxy in &Proxies {
		let Wire = format!(
			"scm.{}",
			Proxy.strip_prefix('$').unwrap_or(Proxy.as_str())
		);

		match Routes.get(&Wire) {
			None => {
				Problems.push(format!(
					"stale SCM history wire {Wire}: no generated reverse route fact"
				))
			},

			Some((Kind, Shape, Route_Proxy)) => {
				if Kind != "Request"
					|| Shape != "ExtHostSCM"
					|| Route_Proxy != Proxy
				{
					Problems.push(format!(
						"SCM history route {Wire}: decoder proxy {Proxy}, generated {Kind}/{Shape}/{Route_Proxy}"
					));
				}
			},
		}
	}

	if Problems.is_empty() {
		Out.Pass(
			"scm-history",
			&format!(
				"{} SCM history payload decoders derive wires/proxies that match generated ExtHostSCM request route facts",
				Proxies.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("scm-history", Problem);
		}
	}
}

/// Validate Mountain's swallow rules and generated Wind rules against Common's
/// declaration.
fn Check_Swallow(Root:&std::path::Path, Out:&mut Report::Report) {
	let Common_Path = Root.join(
		"Element/Common/Configuration/Source/Workbench/IPC/Channel/Route/Swallow.rs",
	);

	let Mountain_Path = Root
		.join("Element/Mountain/Configuration/Source/Shim/SwallowMap/Rules.rs");

	let Wind_Path = Root.join("Element/Wind/Source/Generated/SwallowRules.ts");

	let Exception_Path = Root.join(
		"Element/Maintain/Configuration/Source/Codegen/Generator/SwallowRules/MountainException.rs",
	);

	let (Common_Text, Mountain_Text, Wind_Text, Exception_Text) = match (
		Read_Text(&Common_Path),
		Read_Text(&Mountain_Path),
		Read_Text(&Wind_Path),
		Read_Text(&Exception_Path),
	) {
		(Ok(Common), Ok(Mountain), Ok(Wind), Ok(Exception)) => {
			(Common, Mountain, Wind, Exception)
		},

		(Err(Why), ..)
		| (_, Err(Why), ..)
		| (_, _, Err(Why), _)
		| (_, _, _, Err(Why)) => {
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

	// Mountain rules: (Pattern, Action, Target).
	let Mountain_Tail =
		Mountain_Text.split("static Const").nth(1).unwrap_or(&Mountain_Text);

	let mut Mountain_Rules:Vec<(String, String, String)> = Vec::new();

	for Block in Mountain_Tail.split("Rule::Struct").skip(1) {
		let Action = Read_Between(Block, "action:SwallowAction::Enum::", ",");

		let Pattern = Read_Between(Block, "pattern:\"", "\"");

		let Target = Read_Between(Block, "Target:RedirectTarget::Enum::", ",");

		if let (Some(Action), Some(Pattern), Some(Target)) =
			(Action, Pattern, Target)
		{
			Mountain_Rules.push((Pattern, Action, Target));
		}
	}

	// Wind generated rows: (pattern, action, redirectTo).
	let Wind_Tail =
		Wind_Text.split("export const Rules").nth(1).unwrap_or(&Wind_Text);

	let Wind_Values = Read_Quoted(Wind_Tail);

	let mut Wind_Rows:Vec<(String, String, String)> = Vec::new();

	for Chunk in Wind_Values.chunks(3) {
		if let [Pattern, Action, Redirect] = Chunk {
			Wind_Rows.push((Pattern.clone(), Action.clone(), Redirect.clone()));
		}
	}

	// Typed Mountain `Omit` exceptions justify absent Common rows.
	let Exception_Tail =
		Exception_Text.split("const Const").nth(1).unwrap_or(&Exception_Text);

	let mut Omitted:BTreeSet<String> = BTreeSet::new();

	for Block in Exception_Tail.split("Enum::Omit").skip(1) {
		if let Some(Pattern) = Read_Between(Block, "Pattern:\"", "\"") {
			Omitted.insert(Pattern);
		}
	}

	let mut Problems:Vec<String> = Vec::new();

	// Mountain rules must be justified by a Common declaration row.
	for (Pattern, Action, Target) in &Mountain_Rules {
		match Common_Rows.iter().find(|(Channel, _, _)| Channel == Pattern) {
			None => Problems.push(format!(
				"swallowed effect {Pattern} ({Action}/{Target}) has no row in Common Route::Swallow"
			)),

			Some((_, Kind, Owner)) => {
				let Expected_Action = if Kind == "Discard" { "Discard" } else { "Swallow" };

				let Expected_Target = if Expected_Action == "Discard" {
					"None"
				} else if Pattern == "output:" && Owner == "Mountain" {
					// Mountain routes output through its dedicated Output sink.
					"Output"
				} else {
					Owner.as_str()
				};

				if Action != Expected_Action || Target != Expected_Target {
					Problems.push(format!(
						"swallowed effect {Pattern}: Mountain {Action}/{Target}, Common {Kind}/{Owner}"
					));
				}
			},
		}
	}

	// Generated Wind rows must equal the projection of Common rows.
	let Expected_Wind:Vec<(String, String, String)> = Common_Rows
		.iter()
		.map(|(Channel, Kind, Owner)| {
			let Action = if Kind == "Discard" { "DISCARD" } else { "SWALLOW" };

			let Redirect =
				if Kind == "Discard" { "None" } else { Owner.as_str() };

			(Channel.clone(), Action.to_string(), Redirect.to_string())
		})
		.collect();

	let Wind_Set:BTreeSet<(String, String, String)> =
		Wind_Rows.iter().cloned().collect();

	let Expected_Set:BTreeSet<(String, String, String)> =
		Expected_Wind.iter().cloned().collect();

	for Missing in Expected_Set.difference(&Wind_Set) {
		Problems.push(format!(
			"stale Wind SwallowRules.ts: missing {} -> {}/{}",
			Missing.0, Missing.1, Missing.2
		));
	}

	for Extra in Wind_Set.difference(&Expected_Set) {
		Problems.push(format!(
			"stale Wind SwallowRules.ts: extra {} -> {}/{}",
			Extra.0, Extra.1, Extra.2
		));
	}

	if Problems.is_empty() {
		Out.Pass(
			"swallow-map",

			&format!(
				"{} Mountain rules are justified by Common Route::Swallow; Wind SwallowRules.ts matches all {} declared rows",
				Mountain_Rules.len(),
				Common_Rows.len()
			),
		);
	} else {
		for Problem in &Problems {
			Out.Error("swallow-map", Problem);
		}
	}

	// Common rows Mountain's Rust shim does not cover (prefix rules cover their
	// family).
	let mut Uncovered:Vec<String> = Common_Rows
		.iter()
		.filter(|(Channel, ..)| {
			!Omitted.contains(Channel.as_str())
				&& !Mountain_Rules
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
				"Common Route::Swallow rows not covered by Mountain Shim::SwallowMap::Rules or a typed MountainException::Enum::Omit: {}; declare each intentional omission as a typed exception with a reason or generate the Rust table from the single declaration",
				Uncovered.join(", ")
			),
		);
	}
}

/// Validate generated Mountain effect claims and the pinned count against
/// the typed `Store::Upstream::EffectClaim` rows.
fn Check_Effect_Claims(Root:&std::path::Path, Out:&mut Report::Report) {
	let Fact_Path = Root.join("Target/Knowledge.redb");

	let Generated_Path = Root
		.join("Element/Mountain/Configuration/Generated/Rest/EffectClaims.rs");

	let Pin_Path = Root.join(
		"Element/Maintain/Configuration/Source/Derive/Transport/Policy/Pin/EffectClaimCount.rs",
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

	let mut Generated_Rows:Vec<(String, String, String)> = Vec::new();

	for Line in Generated_Text.lines() {
		let Trimmed = Line.trim();

		if !Trimmed.starts_with('(') {
			continue;
		}

		let Values = Read_Quoted(Trimmed);

		if let [Domain, Method, Kind] = Values.as_slice() {
			Generated_Rows.push((Domain.clone(), Method.clone(), Kind.clone()));
		}
	}

	let mut Problems:Vec<String> = Vec::new();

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

	let Pin_Value = Read_Between(&Pin_Text, "pub const Const:usize = ", ";")
		.and_then(|Value| Value.trim().parse::<usize>().ok());

	match Pin_Value {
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

/// Validate generated asset tables against their facts.
fn Check_Asset_Tables(Root:&std::path::Path, Out:&mut Report::Report) {
	let Store_Path = Root.join("Target/Knowledge.redb");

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

	let mut Fact_Themes:BTreeSet<String> = BTreeSet::new();

	for Extension in &Contributions.Extensions {
		for Theme in &Extension.Themes {
			Fact_Themes.insert(format!(
				"{}|{}|{}|{}|{}",
				Extension.ID, Theme.ID, Theme.Path, Theme.Kind, Theme.UITheme
			));
		}
	}

	let mut Generated_Themes:BTreeSet<String> = BTreeSet::new();

	let Theme_Tail = Themes_Text
		.split("export const THEME_ROWS")
		.nth(1)
		.unwrap_or(&Themes_Text);

	for Block in Theme_Tail.split("ExtensionID: \"").skip(1) {
		let Extension = Block.split('"').next().unwrap_or("");

		let Field = |Label:&str| -> String {
			Read_Between(Block, &format!("\n\t\t{Label}: \""), "\"")
				.unwrap_or_default()
		};

		Generated_Themes.insert(format!(
			"{Extension}|{}|{}|{}|{}",
			Field("ID"),
			Field("Path"),
			Field("Kind"),
			Field("UITheme")
		));
	}

	for Missing in Fact_Themes.difference(&Generated_Themes) {
		Problems.push(format!("Themes.ts missing fact theme row {Missing}"));
	}

	for Extra in Generated_Themes.difference(&Fact_Themes) {
		Problems.push(format!("Themes.ts stale theme row {Extra}"));
	}

	let MIME_Tail =
		MIME_Text.split("pub const ROWS").nth(1).unwrap_or(&MIME_Text);

	let MIME_Values = Read_Quoted(MIME_Tail);

	let mut Source_MIME:BTreeSet<(String, String)> = BTreeSet::new();

	for Chunk in MIME_Values.chunks(2) {
		if let [Extension, Media_Type] = Chunk {
			Source_MIME.insert((Extension.clone(), Media_Type.clone()));
		}
	}

	let mut Generated_MIME:BTreeSet<(String, String)> = BTreeSet::new();

	for Line in Tables_Text.lines() {
		let Trimmed = Line.trim();

		if !Trimmed.starts_with("MIMERow {") {
			continue;
		}

		let Values = Read_Quoted(Trimmed);

		if let [Extension, Media_Type, _Bare] = Values.as_slice() {
			Generated_MIME.insert((Extension.clone(), Media_Type.clone()));
		}
	}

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

/// Compare hand-written directory fences with the shared `Runtime/Walk/Skip`
/// owner.
fn Check_Directory_Fence(Root:&std::path::Path, Out:&mut Report::Report) {
	let Shared_Directory =
		Root.join("Element/Maintain/Configuration/Source/Runtime/Walk/Skip");

	let mut Shared:BTreeSet<String> = BTreeSet::new();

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

	let Lists:[(&str, &str); 4] = [
		(
			"Gate/Shell/Skip.rs",
			"Element/Maintain/Configuration/Source/Gate/Shell/Skip.rs",
		),
		(
			"Launch/Watcher/Skip.rs",
			"Element/Maintain/Configuration/Source/Run/Lifecycle/Process/Orchestrate/Launch/Watcher/Skip.rs",
		),
		(
			"Exchange/Atlas/Skip.rs",
			"Element/Exchange/Configuration/Source/Atlas/Skip.rs",
		),
		(
			"Water/ResearchKeys/Boundary/Contract/Skip.rs",
			"Element/Water/Research/Keys/Source/Boundary/Contract/Skip.rs",
		),
	];

	for (Label, Relative) in Lists {
		let Text = match Read_Text(&Root.join(Relative)) {
			Ok(Text) => Text,

			Err(Why) => {
				Out.Warn("directory-fence", &format!("{Label}: {Why}"));

				continue;
			},
		};

		let Tail = if Text.contains("matches!(") {
			Text.split("matches!(").nth(1).unwrap_or(&Text)
		} else {
			Text.split("const Const").nth(1).unwrap_or(&Text)
		};

		let Names:BTreeSet<String> = Read_Quoted(Tail).into_iter().collect();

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

use std::collections::{BTreeMap, BTreeSet};

use crate::Validate::{
	Options,
	Report,
	Repository::{Read_JSON, Read_Text},
};
