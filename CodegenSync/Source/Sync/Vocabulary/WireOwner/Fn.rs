//! # CodegenSync::Sync::Vocabulary::WireOwner::Fn: derive the typed per-wire owner rows and stock channel mapping
//!
//! ## Contract
//!
//! - `Fn(LandRoot, HandlerRows) -> Type<Rows>`: classify every Common IPC
//!   wire from the existing owners (handler rows, Mountain dispatcher arms,
//!   tier baselines, Cocoon bridge and discard acknowledgements) and map every
//!   distinct Rest stock channel to its Land wire domain/alias or typed disable
//!   row.
//! - `Stock_Rows(LandRoot, WireRows)`: the stock-channel half of the same
//!   derivation, also used by the Sync material digest so the pre-render cache
//!   keys on the upstream channels fact.
//! - `MUST` refuse an `Unimplemented` wire and an unmapped stock channel with
//!   `Enum::Manifest`, so `Maintain Codegen Sync --Check`, `Maintain Gate`
//!   (`CodegenCheck`) and `Maintain Build` fail instead of emitting an unowned
//!   wire or channel.

/// Derive the per-wire owner rows and stock channel mapping rows.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the dispatcher, vocabulary or tier baseline
/// cannot be read or parsed, when a wire has no typed owner, or when a Rest
/// stock channel has no Land mapping and no typed disable row.
pub fn Fn(LandRoot:&Path, HandlerRows:&[Record::Struct]) -> Type<super::Rows> {
	let Invoke_Text = std::fs::read_to_string(LandRoot.join(super::Constants::Invoke))
		.map_err(|Why| {
			Enum::Manifest(format!(
				"wire-owner: cannot read `{}`: {Why}",
				super::Constants::Invoke
			))
		})?;

	let Vocabulary_Path = LandRoot.join(super::super::Handler::Constants::Vocabulary::Const);

	let Vocabulary_Text = std::fs::read_to_string(&Vocabulary_Path).map_err(|Why| {
		Enum::Manifest(format!(
			"wire-owner: cannot read `{}`: {Why}",
			Vocabulary_Path.display()
		))
	})?;

	let Vocabulary = Vocabulary_Map(&Vocabulary_Text);

	let Arms = Arms(&Invoke_Text, &Vocabulary)?;

	let Tier_Defaults = Tier_Defaults(LandRoot)?;

	let Handler_Wires:BBTreeSet<String> =
		HandlerRows.iter().map(|Each| Each.WireName.clone()).collect();

	let mut Wires:Vec<super::WireRow> = Vec::new();

	let mut Unimplemented:Vec<String> = Vec::new();

	for Variant in Common::IPC::Channel::Enum::All() {
		let Wire = Variant.AsStr().to_string();

		let (Class, Detail) =
			Classify(&Wire, &Handler_Wires, &Arms, &Tier_Defaults);

		if Class == "Unimplemented" {
			Unimplemented.push(Wire.clone());
		}

		Wires.push(super::WireRow { Wire, Class, Detail });
	}

	if !Unimplemented.is_empty() {
		return Err(Enum::Manifest(format!(
			"wire-owner: {} IPC wire(s) have no typed owner: {}",
			Unimplemented.len(),
			Unimplemented.join(", ")
		)));
	}

	let Stock = Stock_Rows(LandRoot)?;

	let NativeHost = Native_Host_Methods(LandRoot)?;

	Ok(super::Rows { Wires, Stock, NativeHost })
}

/// Derive one row per upstream `ICommonNativeHostService` method from the Rest
/// `schemas` fact and the Mountain `NativeHost::Router` routes.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the schemas fact or router cannot be read,
/// when the upstream nativeHost interface is absent, or when an upstream
/// method has no `NativeHost::Router` arm.
pub fn Native_Host_Methods(LandRoot:&Path) -> Type<Vec<super::NativeHostRow>> {
	let Knowledge = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Schemas = ::Generator::Fact::Read::Fn(
		&Knowledge,
		"schemas",
		Store::Contract::Schema::Read,
	)
	.map_err(|Why| {
		Enum::Manifest(format!("wire-owner: Rest schemas fact: {Why}"))
	})?;

	let mut Pending:Vec<String> =
		vec![String::from(super::Constants::NativeHostInterface)];

	let mut Visited:BBTreeSet<String> = BBTreeSet::new();

	let mut Methods:BBTreeSet<String> = BBTreeSet::new();

	let mut Found_Interface = false;

	while let Some(Name) = Pending.pop() {
		if !Visited.insert(Name.clone()) {
			continue;
		}

		for Schema in &Schemas {
			if Schema.Name != Name {
				continue;
			}

			Found_Interface = true;

			for Member in &Schema.Members {
				if Member.Kind == "method" {
					Methods.insert(Member.Name.clone());
				}
			}

			for Parent in &Schema.Extends {
				Pending.push(Parent.clone());
			}
		}
	}

	if !Found_Interface {
		return Err(Enum::Manifest(format!(
			"wire-owner: Rest schemas fact has no `{}` interface row; run `Rest Inspect Fact`",
			super::Constants::NativeHostInterface
		)));
	}

	if Methods.is_empty() {
		return Err(Enum::Manifest(format!(
			"wire-owner: `{}` declares no method members in the Rest schemas fact",
			super::Constants::NativeHostInterface
		)));
	}

	let Vocabulary_Path = LandRoot.join(super::super::Handler::Constants::Vocabulary::Const);

	let Vocabulary_Text = std::fs::read_to_string(&Vocabulary_Path).map_err(|Why| {
		Enum::Manifest(format!(
			"wire-owner: cannot read `{}`: {Why}",
			Vocabulary_Path.display()
		))
	})?;

	let Vocabulary = Vocabulary_Map(&Vocabulary_Text);

	let Router_Text = std::fs::read_to_string(
		LandRoot.join(super::Constants::NativeHostRouter),
	)
	.map_err(|Why| {
		Enum::Manifest(format!(
			"wire-owner: cannot read `{}`: {Why}",
			super::Constants::NativeHostRouter
		))
	})?;

	let Routed = Routed_Wires(&Router_Text, &Vocabulary)?;

	let mut Rows:Vec<super::NativeHostRow> = Vec::new();

	let mut Unimplemented:Vec<String> = Vec::new();

	for Method in &Methods {
		let Wire = format!("nativeHost:{}", Method);

		let (Class, Detail) = Native_Host_Class(&Wire, &Routed);

		if Class == "Unimplemented" {
			Unimplemented.push(Method.clone());
		}

		Rows.push(super::NativeHostRow {
			Wire,

			Method:Method.clone(),

			Class,

			Detail,
		});
	}

	if !Unimplemented.is_empty() {
		return Err(Enum::Manifest(format!(
			"wire-owner: {} upstream nativeHost method(s) have no owner: {}",
			Unimplemented.len(),
			Unimplemented.join(", ")
		)));
	}

	Ok(Rows)
}

/// Classify one upstream nativeHost wire against the Mountain router routes.
fn Native_Host_Class(Wire:&str, Routed:&BBTreeSet<String>) -> (&'static str, String) {
	if Routed.iter().any(|Each| Each == Wire) {
		return ("MountainHandler", String::from("NativeHost::Router"));
	}

	("Unimplemented", String::new())
}

/// Collect every `nativeHost:` wire matched by a `NativeHost::Router` row.
fn Routed_Wires(
	Text:&str,

	Vocabulary:&BBTreeMap<String, String>,
) -> Type<BBTreeSet<String>> {
	let Stream:proc_macro2::TokenStream = Text.parse().map_err(|Why| {
		Enum::Manifest(format!("wire-owner: nativeHost router tokens: {Why}"))
	})?;

	let mut Macros:Vec<proc_macro2::Group> = Vec::new();

	Find_Triggers(Stream, &mut Macros);

	let mut Wires:BBTreeSet<String> = BBTreeSet::new();

	for Macro in Macros {
		let Tokens:Vec<proc_macro2::TokenTree> = Macro.stream().into_iter().collect();

		let Some(Rows) = Rows_Group(&Tokens) else {
			continue;
		};

		let mut Raw_Arms:Vec<Vec<proc_macro2::TokenTree>> = Vec::new();

		let mut Current:Vec<proc_macro2::TokenTree> = Vec::new();

		for Token in Rows.stream() {
			if let proc_macro2::TokenTree::Punct(Punct) = &Token {
				if Punct.as_char() == ',' {
					if !Current.is_empty() {
						Raw_Arms.push(std::mem::take(&mut Current));
					}

					continue;
				}
			}

			Current.push(Token);
		}

		if !Current.is_empty() {
			Raw_Arms.push(Current);
		}

		for Raw in Raw_Arms {
			for Wire in Pattern_Wires(&Raw, Vocabulary) {
				if Wire.starts_with("nativeHost:") {
					Wires.insert(Wire);
				}
			}
		}
	}

	Ok(Wires)
}

/// Extract every string-literal and vocabulary-constant wire from one arm's
/// pattern tokens (the tokens before the top-level `=>`).
fn Pattern_Wires(
	Tokens:&[proc_macro2::TokenTree],

	Vocabulary:&BBTreeMap<String, String>,
) -> Vec<String> {
	let mut Arrow:Option<usize> = None;

	for Index in 0..Tokens.len().saturating_sub(1) {
		let Equal = matches!(&Tokens[Index], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '=');

		let Greater = matches!(&Tokens[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '>');

		if Equal && Greater {
			Arrow = Some(Index);

			break;
		}
	}

	let End = Arrow.unwrap_or(Tokens.len());

	let Pattern = Flatten(&Tokens[..End]);

	let mut Out:Vec<String> = Vec::new();

	let mut Index = 0usize;

	while Index < Pattern.len() {
		match &Pattern[Index] {
			Flat::Str(Value) => Out.push(Value.clone()),

			Flat::Ident(Name) if Name == "IPC" => {
				if Index >= 5 && Index + 3 < Pattern.len() {
					let Before = matches!(&Pattern[Index - 1], Flat::Punct(':'))
						&& matches!(&Pattern[Index - 2], Flat::Punct(':'))
						&& matches!(&Pattern[Index - 3], Flat::Ident(Each) if Each == "Vocabulary");

					let After = matches!(&Pattern[Index + 1], Flat::Punct(':'))
						&& matches!(&Pattern[Index + 2], Flat::Punct(':'));

					if Before && After {
						if let Flat::Ident(Constant) = &Pattern[Index + 3] {
							if let Some(Wire) = Vocabulary.get(Constant) {
								Out.push(Wire.clone());
							}
						}
					}
				}
			}

			_ => {}
		}

		Index += 1;
	}

	Out
}

/// Derive the stock main-process channel mapping rows from the Rest `channels` fact.
///
/// # Errors
///
/// Returns `Enum::Manifest` when the channels fact cannot be read, when a
/// disable row names an unknown reason, or when a stock channel has no Land
/// wire domain, alias or typed disable row.
pub fn Stock_Rows(LandRoot:&Path) -> Type<Vec<super::StockRow>> {
	let Knowledge = LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Channels = ::Generator::Fact::Read::Fn(
		&Knowledge,
		"channels",
		Store::Contract::Channel::Read,
	)
	.map_err(|Why| {
		Enum::Manifest(format!("wire-owner: Rest channels fact: {Why}"))
	})?;

	let mut Domains:BBTreeSet<String> = BBTreeSet::new();

	for Variant in Common::IPC::Channel::Enum::All() {
		let Wire = Variant.AsStr();

		let Domain = Wire.split(':').next().unwrap_or(Wire);

		Domains.insert(Domain.to_string());
	}

	let mut Names:Vec<String> = Channels
		.iter()
		.map(|Each| Each.ID.clone())
		.filter(|Each| !Each.is_empty())
		.collect();

	Names.sort();

	Names.dedup();

	let mut Stock:Vec<super::StockRow> = Vec::new();

	let mut Unmapped:Vec<String> = Vec::new();

	for Name in Names {
		if let Some((_, Target)) = Common::IPC::Channel::Route::Alias
			.iter()
			.find(|(Channel, _)| *Channel == Name.as_str())
		{
			Stock.push(super::StockRow {
				Channel:Name,
				Disposition:"Mapped",
				Target:(*Target).to_string(),
				Reason:String::new(),
			});

			continue;
		}

		if Domains.contains(&Name) {
			Stock.push(super::StockRow {
				Channel:Name.clone(),
				Disposition:"Mapped",
				Target:Name,
				Reason:String::new(),
			});

			continue;
		}

		if let Some((_, Reason)) = Common::IPC::Channel::Route::StockChannel
			.iter()
			.find(|(Channel, _)| *Channel == Name.as_str())
		{
			if !super::DISABLE_REASONS.contains(Reason) {
				return Err(Enum::Manifest(format!(
					"wire-owner: stock channel `{Name}` names unknown disable reason `{Reason}`"
				)));
			}

			Stock.push(super::StockRow {
				Channel:Name,
				Disposition:"Disabled",
				Target:String::new(),
				Reason:(*Reason).to_string(),
			});

			continue;
		}

		Unmapped.push(Name);
	}

	if !Unmapped.is_empty() {
		return Err(Enum::Manifest(format!(
			"wire-owner: {} stock channel(s) have no Land wire mapping and no typed disable row in Common::IPC::Channel::Route::StockChannel: {}",
			Unmapped.len(),
			Unmapped.join(", ")
		)));
	}

	Ok(Stock)
}

/// One parsed `MountainIPCInvoke` dispatch arm.
#[derive(Debug, Clone, Default)]
struct Arm {
	Exact:Vec<String>,
	Prefixes:Vec<String>,
	Tier:Option<String>,
	NegTier:Option<String>,
	Cocoon:bool,
	Forward:bool,
	Discard:bool,
	DiscardOnly:bool,
}

/// One flattened token of a pattern or arm body.
#[derive(Debug, Clone)]
enum Flat {
	Str(String),
	Ident(String),
	Punct(char),
}

/// Classify one wire from the existing owners.
fn Classify(
	Wire:&str,
	Handler_Wires:&BBTreeSet<String>,
	Arms:&[Arm],
	Tier_Defaults:&BBTreeMap<String, String>,
) -> (&'static str, String) {
	if Wire.starts_with("cocoon:") {
		return ("CocoonBridge", String::from("Cocoon::Notify/Request bridge"));
	}

	if Wire == "MountainIPCInvoke" {
		return (
			"MountainHandler",
			String::from("DispatchMatch::Invoke::MountainIPCInvoke::Fn"),
		);
	}

	if Handler_Wires.iter().any(|Each| Each == Wire) {
		return ("MountainHandler", String::from("HandlerRegistry"));
	}

	for Arm in Arms {
		let Matched = Arm.Exact.iter().any(|Each| Each == Wire)
			|| Arm.Prefixes.iter().any(|Each| Wire.starts_with(Each.as_str()));

		if !Matched {
			continue;
		}

		if let Some(Tier) = &Arm.Tier {
			if !Routes_To_Node(Tier, Tier_Defaults) {
				continue;
			}
		}

		if let Some(Tier) = &Arm.NegTier {
			if Routes_To_Node(Tier, Tier_Defaults) {
				continue;
			}
		}

		let Detail = Arm
			.Prefixes
			.first()
			.cloned()
			.or_else(|| Arm.Exact.first().cloned())
			.unwrap_or_default();

		if Arm.Cocoon {
			return ("CocoonBridge", Detail);
		}

		if Arm.Forward {
			if let Some(Tier) = &Arm.Tier {
				if Routes_To_Node(Tier, Tier_Defaults) {
					return ("NodeTier", Tier.clone());
				}
			}
		}

		if Arm.Discard && Arm.DiscardOnly {
			return ("DiscardAck", Detail);
		}

		return ("MountainPrefixArm", Detail);
	}

	("Unimplemented", String::new())
}

/// Whether a `Tier*` capability routes to Cocoon under its compile-time baseline.
fn Routes_To_Node(Tier:&str, Tier_Defaults:&BBTreeMap<String, String>) -> bool {
	match Tier_Defaults.get(Tier) {
		Some(Value) => Value == "Node" || Value == "NodeDeferred",

		None => false,
	}
}

/// Read the `Store::Foundation::Vocabulary::IPC` constant map.
fn Vocabulary_Map(Text:&str) -> BBTreeMap<String, String> {
	let mut Map:BBTreeMap<String, String> = BBTreeMap::new();

	let Ok(File) = syn::parse_file(Text) else {
		return Map;
	};

	for Item in &File.items {
		if let syn::Item::Mod(Module) = Item {
			if !Module.ident.eq("IPC") {
				continue;
			}

			if let Some((_, Items)) = &Module.content {
				for Each in Items {
					if let syn::Item::Const(Constant) = Each {
						if let syn::Expr::Lit(Literal) = &*Constant.expr {
							if let syn::Lit::Str(Value) = &Literal.lit {
								Map.insert(
									Constant.ident.to_string(),
									Value.value(),
								);
							}
						}
					}
				}
			}
		}
	}

	Map
}

/// Read the compile-time default of every `Tier*.rs` baseline.
fn Tier_Defaults(LandRoot:&Path) -> Type<BBTreeMap<String, String>> {
	let mut Map:BBTreeMap<String, String> = BBTreeMap::new();

	let mut Pending:Vec<PathBuf> = vec![LandRoot.join(super::Constants::TierBaseline)];

	while let Some(At) = Pending.pop() {
		let Entries = std::fs::read_dir(&At).map_err(|Why| {
			Enum::Manifest(format!(
				"wire-owner: tier baseline `{}`: {Why}",
				At.display()
			))
		})?;

		for Entry in Entries {
			let Entry = Entry.map_err(|Why| {
				Enum::Manifest(format!(
					"wire-owner: tier baseline entry: {Why}"
				))
			})?;

			let Path = Entry.path();

			if Path.is_dir() {
				Pending.push(Path);

				continue;
			}

			if Path.extension().and_then(|Each| Each.to_str()) != Some("rs") {
				continue;
			}

			let Some(Name) = Path.file_stem().and_then(|Each| Each.to_str()) else {
				continue;
			};

			if !Name.starts_with("Tier") {
				continue;
			}

			let Text = std::fs::read_to_string(&Path).map_err(|Why| {
				Enum::Manifest(format!(
					"wire-owner: tier baseline `{}`: {Why}",
					Path.display()
				))
			})?;

			if let Some(Value) = Default_Tier(&Text) {
				Map.insert(Name.to_string(), Value);
			}
		}
	}

	Ok(Map)
}

/// The `None => "..."` default value of one tier baseline source.
fn Default_Tier(Text:&str) -> Option<String> {
	let Start = Text.find("None")?;

	let Rest = &Text[Start..];

	let Arrow = Rest.find("=>")?;

	let After = &Rest[Arrow + 2..];

	let Open = After.find('"')?;

	let Tail = &After[Open + 1..];

	let Close = Tail.find('"')?;

	Some(Tail[..Close].to_string())
}

/// Parse every `Compositional::Trigger!` `Rows` arm in source order.
fn Arms(Text:&str, Vocabulary:&BBTreeMap<String, String>) -> Type<Vec<Arm>> {
	let Stream:proc_macro2::TokenStream = Text.parse().map_err(|Why| {
		Enum::Manifest(format!("wire-owner: dispatcher tokens: {Why}"))
	})?;

	let mut Triggers:Vec<proc_macro2::Group> = Vec::new();

	Find_Triggers(Stream, &mut Triggers);

	let mut Out:Vec<Arm> = Vec::new();

	for Trigger in Triggers {
		let Tokens:Vec<proc_macro2::TokenTree> = Trigger.stream().into_iter().collect();

		let Some(Rows) = Rows_Group(&Tokens) else {
			continue;
		};

		let mut Raw_Arms:Vec<Vec<proc_macro2::TokenTree>> = Vec::new();

		let mut Current:Vec<proc_macro2::TokenTree> = Vec::new();

		for Token in Rows.stream() {
			if let proc_macro2::TokenTree::Punct(Punct) = &Token {
				if Punct.as_char() == ',' {
					if !Current.is_empty() {
						Raw_Arms.push(std::mem::take(&mut Current));
					}

					continue;
				}
			}

			Current.push(Token);
		}

		if !Current.is_empty() {
			Raw_Arms.push(Current);
		}

		for Raw in Raw_Arms {
			if let Some(Arm_Value) = Arm_Of(&Raw, Vocabulary) {
				Out.push(Arm_Value);
			}
		}
	}

	Ok(Out)
}

/// Collect every `Compositional::Trigger!` or `Compositional::Lookup!` group in the token stream.
fn Find_Triggers(Tokens:proc_macro2::TokenStream, Out:&mut Vec<proc_macro2::Group>) {
	let List:Vec<proc_macro2::TokenTree> = Tokens.into_iter().collect();

	let mut Index = 0usize;

	while Index < List.len() {
		if let proc_macro2::TokenTree::Ident(Ident) = &List[Index] {
			if Ident == "Compositional" && Index + 5 < List.len() {
				let Colon_1 = matches!(&List[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');
				let Colon_2 = matches!(&List[Index + 2], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');
				let Trigger = matches!(&List[Index + 3], proc_macro2::TokenTree::Ident(Each) if Each == "Trigger" || Each == "Lookup");
				let Bang = matches!(&List[Index + 4], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '!');

				if Colon_1 && Colon_2 && Trigger && Bang {
					if let proc_macro2::TokenTree::Group(Group) = &List[Index + 5] {
						if Group.delimiter() == proc_macro2::Delimiter::Brace {
							Out.push(Group.clone());

							Index += 6;

							continue;
						}
					}
				}
			}
		}

		if let proc_macro2::TokenTree::Group(Group) = &List[Index] {
			Find_Triggers(Group.stream(), Out);
		}

		Index += 1;
	}
}

/// The `Rows: { ... }` group of one `Trigger!` invocation.
fn Rows_Group(Tokens:&[proc_macro2::TokenTree]) -> Option<proc_macro2::Group> {
	for Index in 0..Tokens.len() {
		if let proc_macro2::TokenTree::Ident(Ident) = &Tokens[Index] {
			if Ident == "Rows" && Index + 2 < Tokens.len() {
				let Colon = matches!(&Tokens[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == ':');

				if Colon {
					if let proc_macro2::TokenTree::Group(Group) = &Tokens[Index + 2] {
						if Group.delimiter() == proc_macro2::Delimiter::Brace {
							return Some(Group.clone());
						}
					}
				}
			}
		}
	}

	None
}

/// Parse one raw arm token list into an `Arm`, or `None` when it has no `=>`.
fn Arm_Of(Tokens:&[proc_macro2::TokenTree], Vocabulary:&BBTreeMap<String, String>) -> Option<Arm> {
	let mut Arrow:Option<usize> = None;

	for Index in 0..Tokens.len().saturating_sub(1) {
		let Equal = matches!(&Tokens[Index], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '=');
		let Greater = matches!(&Tokens[Index + 1], proc_macro2::TokenTree::Punct(Each) if Each.as_char() == '>');

		if Equal && Greater {
			Arrow = Some(Index);

			break;
		}
	}

	let Arrow = Arrow?;

	let Pattern = Flatten(&Tokens[..Arrow]);

	let Body = Flatten(&Tokens[Arrow + 2..]);

	let mut Arm = Arm::default();

	let mut Index = 0usize;

	while Index < Pattern.len() {
		match &Pattern[Index] {
			Flat::Str(Value) => {
				if Value.contains(':')
					|| Value.chars().next().is_some_and(|Each| Each.is_ascii_uppercase())
				{
					Arm.Exact.push(Value.clone());
				}
			}

			Flat::Ident(Name) if Name == "IPC" => {
				if Index >= 5 && Index + 3 < Pattern.len() {
					let Before = matches!(&Pattern[Index - 1], Flat::Punct(':'))
						&& matches!(&Pattern[Index - 2], Flat::Punct(':'))
						&& matches!(&Pattern[Index - 3], Flat::Ident(Each) if Each == "Vocabulary");
					let After = matches!(&Pattern[Index + 1], Flat::Punct(':'))
						&& matches!(&Pattern[Index + 2], Flat::Punct(':'));

					if Before && After {
						if let Flat::Ident(Constant) = &Pattern[Index + 3] {
							if let Some(Wire) = Vocabulary.get(Constant) {
								Arm.Exact.push(Wire.clone());
							}
						}
					}
				}
			}

			Flat::Ident(Name) if Name == "starts_with" => {
				if let Some(Flat::Str(Prefix)) = Pattern.get(Index + 1) {
					Arm.Prefixes.push(Prefix.clone());
				}
			}

			Flat::Ident(Name) if Name == "TierRoutesToNode" => {
				let Negated = Index > 0 && matches!(Pattern[Index - 1], Flat::Punct('!'));

				let Tier = Pattern[Index + 1..].iter().find_map(|Each| match Each {
					Flat::Ident(Value) if Value.starts_with("Tier") => Some(Value.clone()),

					_ => None,
				});

				if let Some(Tier) = Tier {
					if Negated {
						Arm.NegTier = Some(Tier);
					} else {
						Arm.Tier = Some(Tier);
					}
				}
			}

			_ => {},
		}

		Index += 1;
	}

	Arm.Forward = Body.iter().any(|Each| matches!(Each, Flat::Ident(Name) if Name == "forward_to_cocoon"));

	Arm.Cocoon = Has_Sequence(&Body, &["Cocoon", ":", ":", "Notify"])
		|| Has_Sequence(&Body, &["Cocoon", ":", ":", "Request"]);

	Arm.Discard = Has_Sequence(&Body, &["Discard", ":", ":", "Ack"]);

	let Has_Await = Body.iter().any(|Each| matches!(Each, Flat::Ident(Name) if Name == "await"));

	let Has_Call = Has_Ident_Bang(&Body, "call");

	let Has_Other_Function = Body.iter().enumerate().any(|(At, Each)| match Each {
		Flat::Ident(Name) if Name == "Fn" || Name == "Route" => !Is_Discard_Ack_Fn(&Body, At),

		_ => false,
	});

	Arm.DiscardOnly = Arm.Discard && !Has_Await && !Has_Call && !Has_Other_Function;

	Some(Arm)
}

/// Flatten a token list recursively into strings, identifiers and punctuation.
fn Flatten(Tokens:&[proc_macro2::TokenTree]) -> Vec<Flat> {
	let mut Out:Vec<Flat> = Vec::new();

	for Token in Tokens {
		match Token {
			proc_macro2::TokenTree::Ident(Ident) => Out.push(Flat::Ident(Ident.to_string())),

			proc_macro2::TokenTree::Punct(Punct) => Out.push(Flat::Punct(Punct.as_char())),

			proc_macro2::TokenTree::Literal(Literal) => {
				let Raw = Literal.to_string();

				if Raw.starts_with('"') && Raw.ends_with('"') && Raw.len() >= 2 {
					Out.push(Flat::Str(Raw[1..Raw.len() - 1].to_string()));
				}
			}

			proc_macro2::TokenTree::Group(Group) => {
				Out.extend(Flatten(&Group.stream().into_iter().collect::<Vec<_>>()));
			}
		}
	}

	Out
}

/// Whether the flattened tokens contain a `Ident : : Ident` style sequence.
fn Has_Sequence(Body:&[Flat], Pattern:&[&str]) -> bool {
	if Pattern.len() > Body.len() {
		return false;
	}

	for Start in 0..=Body.len() - Pattern.len() {
		let mut Matched = true;

		for (Offset, Expected) in Pattern.iter().enumerate() {
			let Hit = match (&Body[Start + Offset], *Expected) {
				(Flat::Ident(Name), "Cocoon" | "Discard" | "Notify" | "Request" | "Ack" | "Fn" | "Route") => Name == Expected,

				(Flat::Punct(Value), ":") => *Value == ':',

				_ => false,
			};

			if !Hit {
				Matched = false;

				break;
			}
		}

		if Matched {
			return true;
		}
	}

	false
}

/// Whether the flattened tokens contain `Ident !`.
fn Has_Ident_Bang(Body:&[Flat], Name:&str) -> bool {
	Body.windows(2).any(|Pair| {
		matches!(&Pair[0], Flat::Ident(Value) if Value == Name)
			&& matches!(&Pair[1], Flat::Punct('!'))
	})
}

/// Whether the `Fn`/`Route` ident at `At` is the `Discard::Ack::Fn` acknowledgement call.
fn Is_Discard_Ack_Fn(Body:&[Flat], At:usize) -> bool {
	if At < 6 {
		return false;
	}

	matches!(&Body[At - 1], Flat::Punct(':'))
		&& matches!(&Body[At - 2], Flat::Punct(':'))
		&& matches!(&Body[At - 3], Flat::Ident(Name) if Name == "Ack")
		&& matches!(&Body[At - 4], Flat::Punct(':'))
		&& matches!(&Body[At - 5], Flat::Punct(':'))
		&& matches!(&Body[At - 6], Flat::Ident(Name) if Name == "Discard")
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn Arm_Rows(Source:&str) -> Vec<Arm> {
		Arms(Source, &BBTreeMap::new()).expect("arms parse")
	}

	#[test]
	fn Classifies_Handler_Bridge_Tier_And_Discard() {
		let Arms = Arm_Rows(
			"Compositional::Trigger! { Match: command.as_str(), Rows: { Store::Foundation::Vocabulary::IPC::Logger_Log => { Discard::Ack::Fn(Reason::New(\"Logger:Forwarded\")) }, \"meteredConnection:\" => { Discard::Ack::Fn(Reason::New(\"Metered\")) }, _ if command.starts_with(\"tasks:\") && TierRoutesToNode(TierTasks, \"TierTasks\") => { forward_to_cocoon!(\"tasks\", command, Arguments) }, _ if command.starts_with(\"terminal:\") && TierRoutesToNode(TierTerminal, \"TierTerminal\") => { forward_to_cocoon!(\"terminal\", command, Arguments) }, command if command.starts_with(\"terminal:\") => { Handle(Arguments).await }, } } }",
		);

		let mut Defaults:BBTreeMap<String, String> = BBTreeMap::new();
		Defaults.insert(String::from("TierTasks"), String::from("Node"));
		Defaults.insert(String::from("TierTerminal"), String::from("Mountain"));

		let Handlers:BBTreeSet<String> = BBTreeSet::new();

		assert_eq!(Classify("logger:log", &Handlers, &Arms, &Defaults).0, "DiscardAck");
		assert_eq!(Classify("meteredConnection:set", &Handlers, &Arms, &Defaults).0, "DiscardAck");
		assert_eq!(Classify("tasks:getTasks", &Handlers, &Arms, &Defaults).0, "NodeTier");
		assert_eq!(Classify("terminal:create", &Handlers, &Arms, &Defaults).0, "MountainPrefixArm");
		assert_eq!(Classify("unknown:wire", &Handlers, &Arms, &Defaults).0, "Unimplemented");
		assert_eq!(Classify("cocoon:notify", &Handlers, &Arms, &Defaults).0, "CocoonBridge");
	}

	#[test]
	fn Routed_Wires_Reads_Lookup_Rows() {
		let mut Vocabulary:BBTreeMap<String, String> = BBTreeMap::new();

		Vocabulary.insert(
			String::from("Native_Host_Show_Toast"),
			String::from("nativeHost:showToast"),
		);

		let Routed = Routed_Wires(
			"Compositional::Lookup! { Match: command, Rows: { Store::Foundation::Vocabulary::IPC::Native_Host_Show_Toast => { Some(Ok(Value::Null)) }, \"nativeHost:hideWindow\" => { Some(Ok(Value::Null)) }, } }",
			&Vocabulary,
		)
		.expect("router rows parse");

		assert!(Routed.iter().any(|Each| Each == "nativeHost:showToast"));
		assert!(Routed.iter().any(|Each| Each == "nativeHost:hideWindow"));
		assert!(!Routed.iter().any(|Each| Each == "nativeHost:missing"));
	}

	#[test]
	fn Native_Host_Methods_Without_Route_Are_Unimplemented() {
		let mut Routed:BBTreeSet<String> = BBTreeSet::new();

		Routed.insert(String::from("nativeHost:showToast"));

		assert_eq!(
			Native_Host_Class("nativeHost:showToast", &Routed).0,
			"MountainHandler"
		);
		assert_eq!(
			Native_Host_Class("nativeHost:missing", &Routed).0,
			"Unimplemented"
		);
	}

	#[test]
	fn Tier_Default_Reads_The_None_Arm() {
		assert_eq!(
			Default_Tier("match option_env!(\"TierTasks\") { Some(Value) => Value, None => \"Node\", };"),
			Some(String::from("Node"))
		);
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use ::DeriveHandler::Handler::Project::Handler as Record;
use ::Generator::Runtime::Error::{Enum, Result::Type};
