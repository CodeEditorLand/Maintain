//! # DeriveTransport::Transport::Project::DispatchGraph: the compact dispatch policy and SkyEvent rows
//!
//! ## Contract
//!
//! - `Fn(Model) -> Result<Vec<Row>, String>` validates the classified origin of
//!   every derived `Transport::Manifest::Entry`, then projects only the
//!   `SkyEvent/` entries into one `Row` each: stable `Key` (`SkyEvent/<wire>`),
//!   `Channel` (channel id or empty), `Method` (handler wire), sorted unique
//!   `Origins`, `Owner` (plane), `Request` (payload shape name, `Name:SchemaID`
//!   when a schema id is present, `None` when the entry carries no shape),
//!   `Response` (`Reply` for `Request`/`ChannelCall`, `None` otherwise),
//!   `Handler` (`Module::Function`), `Swallow` and `Timeout`.
//! - The manifest already owns every non-SkyEvent entry row; the dispatch
//!   projection does not repeat those rows. `IPC/`, `Handler/`, `Reverse/` and
//!   `Protocol/Dispatch/` entries are validated for their origin and then
//!   skipped.
//! - `Swallow` evaluates `Common::IPC::Channel::Route::Swallow::Const` in its
//!   declared order (first prefix match wins, trailing `*` ignored): `Native`
//!   -> `SWALLOW:<Owner>`, `Discard` -> `DISCARD:<Owner>`, no match ->
//!   `PASSTHROUGH`. This is the single provider-policy declaration, never a
//!   second table.
//! - The graph also carries one `Swallow/<pattern>` policy row per
//!   `Common::IPC::Channel::Route::Swallow::Const` row, with `Method` = the
//!   pattern, `Origins` = `["SwallowPolicy"]`, `Owner` = the policy owner and
//!   `Swallow` = the same label the manifest rows derive. The Wind and Mountain
//!   `SwallowMap` consumers read these rows instead of a second generated rule
//!   table.
//! - `Timeout` is a derived class, not a duration: `Cancellable` when the
//!   entry's cancellation policy is supported, `NoReply` for
//!   `Notification`/`Event`/`ChannelEvent`, `BoundedRequest` for
//!   `Request`/`ChannelCall`.
//! - `MUST` refuse an unclassified route: an entry whose id is not one of the
//!   five classified families (`IPC/`, `Handler/`, `SkyEvent/`, `Reverse/`,
//!   `Protocol/Dispatch/`) is an error, so the generator and the build gate
//!   fail instead of emitting a row without an origin (mechanism: `Origins`
//!   returns `Err`).
//! - Rows are sorted by `Key`; `RenderRust` and `RenderTs` share one packed
//!   column encoding (shared string pool, `u16` indices, flat origin list):
//!   `RenderRust` emits the Mountain projection with a `const fn` builder that
//!   materialises the same `ROWS: &[Row]` constant, and `RenderTs` emits the
//!   Wind projection as positional numeric row arrays decoded at load into the
//!   same `DispatchGraph` rows.
//!
//! ## Limits
//!
//! - A projection of the already-joined transport manifest model, not a new
//!   scan: `Request`/`Response` carry the manifest's payload-shape facts, not a
//!   generated DTO type name; `Timeout` is a class derived from the
//!   cancellation policy and kind, not a per-route millisecond value.
//! - Tauri `generate_handler!` command registrations (wire, handler function,
//!   cfg gate) are not manifest entries and are not rows here.

/// One typed dispatch row.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize)]
pub struct Row {
	/// Stable row key (transport manifest entry id).
	pub Key:String,

	/// Channel id the row belongs to, or empty.
	pub Channel:String,

	/// Handler wire / method name.
	pub Method:String,

	/// Sorted upstream origins that contributed the row.
	pub Origins:Vec<String>,

	/// Owning product plane.
	pub Owner:String,

	/// Request/payload shape label.
	pub Request:String,

	/// Response class (`Reply` or `None`).
	pub Response:String,

	/// Handler location (`Module::Function`).
	pub Handler:String,

	/// Swallow policy (`SWALLOW:<Owner>`, `DISCARD:<Owner>` or `PASSTHROUGH`).
	pub Swallow:String,

	/// Timeout class (`Cancellable`, `NoReply` or `BoundedRequest`).
	pub Timeout:String,
}

/// Project every transport entry into one dispatch row.
///
/// # Errors
///
/// Returns a message naming the entry when its id belongs to no classified
/// route family.
pub fn Fn(Model:&super::Model::Struct) -> Result<Vec<Row>, String> {
	let mut Rows:Vec<Row> = Vec::new();

	for EntryRow in &Model.Entries {
		let Origins = Origins(EntryRow)?;

		if !EntryRow.ID.starts_with("SkyEvent/") {
			continue;
		}

		let Channel = EntryRow
			.ChannelID
			.as_ref()
			.map(|Each| Each.AsStr().to_string())
			.unwrap_or_default();

		let Method = EntryRow.Handler.Wire.clone();

		let Request = if EntryRow.Shape.Name.is_empty() {
			String::from("None")
		} else if EntryRow.Shape.SchemaID.is_empty() {
			EntryRow.Shape.Name.clone()
		} else {
			format!("{}:{}", EntryRow.Shape.Name, EntryRow.Shape.SchemaID)
		};

		let Response = match EntryRow.Kind {
			Kind::Request | Kind::ChannelCall => "Reply",

			Kind::Notification | Kind::Event | Kind::ChannelEvent => "None",
		};

		Rows.push(Row {
			Key:EntryRow.ID.clone(),

			Channel,

			Swallow:Swallow(&Method),

			Method,

			Origins,

			Owner:EntryRow.Owner.AsStr().to_string(),

			Request,

			Response:Response.to_string(),

			Handler:format!(
				"{}::{}",
				EntryRow.Handler.Module, EntryRow.Handler.Function
			),

			Timeout:Timeout(EntryRow).to_string(),
		});
	}

	for &(Pattern, Kind, Owner) in Common::IPC::Channel::Route::Swallow {
		Rows.push(Row {
			Key:format!("Swallow/{}", Pattern),

			Channel:String::new(),

			Method:Pattern.to_string(),

			Origins:vec![String::from("SwallowPolicy")],

			Owner:Owner.to_string(),

			Request:String::from("None"),

			Response:String::from("None"),

			Handler:String::from("Common::IPC::Channel::Route::Swallow::Const"),

			Swallow:SwallowLabel(Kind, Owner),

			Timeout:String::from("NoReply"),
		});
	}

	Rows.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	Ok(Rows)
}

/// The classified origin families of a manifest entry, or an error.
fn Origins(EntryRow:&Entry) -> Result<Vec<String>, String> {
	let Some((_, Origin)) = [
		("IPC/", "CommonIPC"),
		("Handler/", "HandlerRegistry"),
		("SkyEvent/", "SkyEvent"),
		("Reverse/", "Reverse"),
		("Protocol/Dispatch/", "Protocol"),
	]
	.iter()
	.find(|(Prefix, _)| EntryRow.ID.starts_with(*Prefix)) else {
		return Err(format!(
			"dispatch-graph: unclassified route `{}`: no origin family (expected IPC/, Handler/, SkyEvent/, Reverse/ or Protocol/Dispatch/)",
			EntryRow.ID
		));
	};

	let mut Origins:Vec<String> = vec![(*Origin).to_string()];

	if EntryRow.EffectClaim.is_some() {
		Origins.push(String::from("EffectClaim"));
	}

	match EntryRow.Shape.Source {
		ShapeSource::None => {},

		ShapeSource::Rest => Origins.push(String::from("RestShape")),

		ShapeSource::Protocol => Origins.push(String::from("ProtocolShape")),

		ShapeSource::Common => Origins.push(String::from("CommonShape")),

		ShapeSource::Proto => Origins.push(String::from("ProtoShape")),
	}

	Origins.sort();

	Origins.dedup();

	Ok(Origins)
}

/// The swallow policy of one method, first prefix match in the single
/// provider-policy declaration wins.
fn Swallow(Method:&str) -> String {
	for &(Pattern, Kind, Owner) in Common::IPC::Channel::Route::Swallow {
		if !Method.starts_with(Pattern.strip_suffix('*').unwrap_or(Pattern)) {
			continue;
		}

		return SwallowLabel(Kind, Owner);
	}

	String::from("PASSTHROUGH")
}

/// The dispatch-graph label of one provider-policy row.
fn SwallowLabel(Kind:&str, Owner:&str) -> String {
	match Kind {
		"Native" => format!("SWALLOW:{Owner}"),

		"Discard" => format!("DISCARD:{Owner}"),

		Other => format!("{Other}:{Owner}"),
	}
}

/// The derived timeout class of one entry.
fn Timeout(EntryRow:&Entry) -> &'static str {
	if EntryRow.Cancellation.Supported {
		return "Cancellable";
	}

	match EntryRow.Kind {
		Kind::Notification | Kind::Event | Kind::ChannelEvent => "NoReply",

		Kind::Request | Kind::ChannelCall => "BoundedRequest",
	}
}

/// Shared compact column encoding for the Rust and TypeScript projections.
struct Columns {
	Strings:Vec<String>,
	Seen:BBTreeMap<String, u16>,
	Key:Vec<u16>,
	Channel:Vec<u16>,
	Method:Vec<u16>,
	Owner:Vec<u16>,
	Request:Vec<u16>,
	Response:Vec<u16>,
	Handler:Vec<u16>,
	Swallow:Vec<u16>,
	Timeout:Vec<u16>,
	Origin_Start:Vec<u16>,
	Origins:Vec<String>,
}

/// Build the shared string pool and per-column indices from dispatch rows.
fn Build_Columns(Rows:&[Row]) -> Columns {
	let mut Strings:Vec<String> = vec![String::new()];

	let mut Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	Seen.insert(String::new(), 0);

	let mut Key:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Channel:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Method:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Owner:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Request:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Response:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Handler:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Swallow:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Timeout:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Origin_Start:Vec<u16> = Vec::with_capacity(Rows.len() + 1);

	let mut Origins:Vec<String> = Vec::new();

	let mut Origin_Count:usize = 0;

	Origin_Start.push(0);

	for Each in Rows {
		Key.push(Intern(&Each.Key, &mut Strings, &mut Seen));

		Channel.push(Intern(&Each.Channel, &mut Strings, &mut Seen));

		Method.push(Intern(&Each.Method, &mut Strings, &mut Seen));

		Owner.push(Intern(&Each.Owner, &mut Strings, &mut Seen));

		Request.push(Intern(&Each.Request, &mut Strings, &mut Seen));

		Response.push(Intern(&Each.Response, &mut Strings, &mut Seen));

		Handler.push(Intern(&Each.Handler, &mut Strings, &mut Seen));

		Swallow.push(Intern(&Each.Swallow, &mut Strings, &mut Seen));

		Timeout.push(Intern(&Each.Timeout, &mut Strings, &mut Seen));

		for Origin in &Each.Origins {
			Origins.push(Origin.clone());

			Origin_Count += 1;
		}

		Origin_Start.push(u16::try_from(Origin_Count).unwrap_or_else(|_| {
			panic!("dispatch graph origins exceed u16::MAX entries")
		}));
	}

	Columns {
		Strings,

		Seen,

		Key,

		Channel,

		Method,

		Owner,

		Request,

		Response,

		Handler,

		Swallow,

		Timeout,

		Origin_Start,

		Origins,
	}
}

/// Render the generated Rust dispatch projection.
pub fn RenderRust(Rows:&[Row]) -> String {
	let mut Text = String::new();

	Text.push_str("// SkyEvent dispatch rows and Swallow policy rows projected from the transport manifest model;\n");

	Text.push_str("// every non-SkyEvent manifest entry is owned by Generated/Transport/Manifest.rs and is not repeated here.\n");

	Text.push_str(
		"// Do not edit by hand; run `Maintain Codegen Transport`.\n\n",
	);

	let _ = write!(
		Text,
		"/// The number of generated dispatch rows.\npub const COUNT: usize = {}usize;\n\n",
		Rows.len()
	);

	Text.push_str("/// One typed dispatch row.\n#[derive(Clone, Copy, Debug)]\npub struct Row {\n");

	Text.push_str("\t/// Stable row key (transport manifest entry id).\n\tpub Key: &'static str,\n\n");

	Text.push_str("\t/// Channel id the row belongs to, or empty.\n\tpub Channel: &'static str,\n\n");

	Text.push_str(
		"\t/// Handler wire / method name.\n\tpub Method: &'static str,\n\n",
	);

	Text.push_str("\t/// Sorted upstream origins that contributed the row.\n\tpub Origins: &'static [&'static str],\n\n");

	Text.push_str(
		"\t/// Owning product plane.\n\tpub Owner: &'static str,\n\n",
	);

	Text.push_str(
		"\t/// Request/payload shape label.\n\tpub Request: &'static str,\n\n",
	);

	Text.push_str("\t/// Response class (`Reply` or `None`).\n\tpub Response: &'static str,\n\n");

	Text.push_str("\t/// Handler location (`Module::Function`).\n\tpub Handler: &'static str,\n\n");

	Text.push_str("\t/// Swallow policy (`SWALLOW:<Owner>`, `DISCARD:<Owner>` or `PASSTHROUGH`).\n\tpub Swallow: &'static str,\n\n");

	Text.push_str("\t/// Timeout class (`Cancellable`, `NoReply` or `BoundedRequest`).\n\tpub Timeout: &'static str,\n}\n\n");

	let Columns = Build_Columns(Rows);

	let Pool:Vec<String> =
		Columns.Strings.iter().map(|Value| RustString(Value)).collect();

	Push_Array(&mut Text, "const STRINGS: &[&str]", &Pool);

	for (Name, Values) in [
		("KEY", &Columns.Key),
		("CHANNEL", &Columns.Channel),
		("METHOD", &Columns.Method),
		("OWNER", &Columns.Owner),
		("REQUEST", &Columns.Request),
		("RESPONSE", &Columns.Response),
		("HANDLER", &Columns.Handler),
		("SWALLOW", &Columns.Swallow),
		("TIMEOUT", &Columns.Timeout),
		("ORIGIN_START", &Columns.Origin_Start),
	] {
		let Tokens:Vec<String> =
			Values.iter().map(|Value| Value.to_string()).collect();

		Push_Array(&mut Text, &format!("const {Name}: &[u16]"), &Tokens);
	}

	let mut Origin_Strings:Vec<String> = Vec::new();

	let mut Origin_Seen:BBTreeMap<String, u16> = BBTreeMap::new();

	let mut Origin_Indices:Vec<u16> = Vec::with_capacity(Columns.Origins.len());

	for Origin in &Columns.Origins {
		Origin_Indices.push(Intern(Origin, &mut Origin_Strings, &mut Origin_Seen));
	}

	let Origin_Pool:Vec<String> =
		Origin_Strings.iter().map(|Value| RustString(Value)).collect();

	Push_Array(&mut Text, "const ORIGIN_STRINGS: &[&str]", &Origin_Pool);

	let Origin_Tokens:Vec<String> =
		Origin_Indices.iter().map(|Value| Value.to_string()).collect();

	Push_Array(&mut Text, "const ORIGIN_INDICES: &[u16]", &Origin_Tokens);

	let Origin_Count = Columns.Origins.len();

	let _ = write!(
		Text,
		"const fn Build_Origins() -> [&'static str; {Origin_Count}] {{\n\tlet mut Rows = [\"\"; {Origin_Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Origin_Count} {{\n\t\tRows[Index] = ORIGIN_STRINGS[ORIGIN_INDICES[Index] as usize];\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Text.push_str("const ORIGINS_ARRAY: [&'static str; ");

	let _ = write!(Text, "{Origin_Count}] = Build_Origins();\n\n");

	Text.push_str("static ORIGINS: &[&str] = &ORIGINS_ARRAY;\n\n");

	Text.push_str(
		"const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n",
	);

	Text.push_str(
		"const fn Origin_Slice(Index: usize) -> &'static [&'static str] {\n\tlet Start = ORIGIN_START[Index] as usize;\n\n\tlet End = ORIGIN_START[Index + 1] as usize;\n\n\tORIGINS.split_at(Start).1.split_at(End - Start).0\n}\n\n",
	);

	Text.push_str("const fn Build_Rows() -> [Row; COUNT] {\n");

	Text.push_str("\tlet mut Rows: [Row; COUNT] = [Row {\n");

	Text.push_str("\t\tKey: \"\",\n\t\tChannel: \"\",\n\t\tMethod: \"\",\n\t\tOrigins: &[],\n\t\tOwner: \"\",\n\t\tRequest: \"\",\n\t\tResponse: \"\",\n\t\tHandler: \"\",\n\t\tSwallow: \"\",\n\t\tTimeout: \"\",\n\t}; COUNT];\n\n");

	Text.push_str("\tlet mut Index = 0usize;\n\n");

	Text.push_str("\twhile Index < COUNT {\n\t\tRows[Index] = Row {\n");

	Text.push_str("\t\t\tKey: Text(STRINGS, KEY, Index),\n");

	Text.push_str("\t\t\tChannel: Text(STRINGS, CHANNEL, Index),\n");

	Text.push_str("\t\t\tMethod: Text(STRINGS, METHOD, Index),\n");

	Text.push_str("\t\t\tOrigins: Origin_Slice(Index),\n");

	Text.push_str("\t\t\tOwner: Text(STRINGS, OWNER, Index),\n");

	Text.push_str("\t\t\tRequest: Text(STRINGS, REQUEST, Index),\n");

	Text.push_str("\t\t\tResponse: Text(STRINGS, RESPONSE, Index),\n");

	Text.push_str("\t\t\tHandler: Text(STRINGS, HANDLER, Index),\n");

	Text.push_str("\t\t\tSwallow: Text(STRINGS, SWALLOW, Index),\n");

	Text.push_str("\t\t\tTimeout: Text(STRINGS, TIMEOUT, Index),\n");

	Text.push_str("\t\t};\n\n\t\tIndex += 1;\n\t}\n\n\tRows\n}\n\n");

	Text.push_str("/// Every dispatch row, sorted by Key.\n");

	Text.push_str("pub const ROWS: &[Row] = &Build_Rows();\n");

	Text
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern(
	Value:&str,

	Strings:&mut Vec<String>,

	Seen:&mut BBTreeMap<String, u16>,
) -> u16 {
	if let Some(Index) = Seen.get(Value) {
		return *Index;
	}

	let Index = u16::try_from(Strings.len()).unwrap_or_else(|_| {
		panic!("dispatch graph string pool exceeds u16::MAX entries")
	});

	Strings.push(Value.to_string());

	Seen.insert(Value.to_string(), Index);

	Index
}

/// Append one `&[...]` array declaration with greedily packed tokens.
fn Push_Array(Text:&mut String, Declaration:&str, Values:&[String]) {
	Text.push_str(Declaration);

	Text.push_str(" = &[\n");

	let mut Line = String::from("\t");

	for Value in Values {
		if Line.len() > 1 && Line.len() + Value.len() + 2 > 100 {
			Text.push_str(&Line);

			Text.push('\n');

			Line = String::from("\t");
		}

		Line.push_str(Value);

		Line.push_str(", ");
	}

	if Line.len() > 1 {
		Text.push_str(&Line);

		Text.push('\n');
	}

	Text.push_str("];\n\n");
}

/// Render the generated TypeScript dispatch projection.
pub fn RenderTs(Rows:&[Row]) -> String {
	let mut Text = String::new();

	Text.push_str(
		"// SkyEvent dispatch rows and Swallow policy rows projected from the transport manifest model; see\n",
	);

	Text.push_str("// Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs for the Rust projection.\n\n");

	Text.push_str("export interface DispatchGraphRow {\n");

	Text.push_str("\treadonly Key: string;\n\n\treadonly Channel: string;\n\n\treadonly Method: string;\n\n\treadonly Origins: readonly string[];\n\n\treadonly Owner: string;\n\n\treadonly Request: string;\n\n\treadonly Response: string;\n\n\treadonly Handler: string;\n\n\treadonly Swallow: string;\n\n\treadonly Timeout: string;\n}\n\n");

	let mut Columns = Build_Columns(Rows);

	let mut Origin_Indices:Vec<Vec<u16>> = Vec::with_capacity(Rows.len());

	let Origins = std::mem::take(&mut Columns.Origins);

	for Index in 0..Rows.len() {
		let Start = Columns.Origin_Start[Index] as usize;

		let End = Columns.Origin_Start[Index + 1] as usize;

		Origin_Indices.push(
			Origins[Start..End]
				.iter()
				.map(|Origin| {
					Intern(Origin, &mut Columns.Strings, &mut Columns.Seen)
				})
				.collect(),
		);
	}

	Text.push_str("const DispatchGraphStrings: readonly string[] = [\n");

	for Value in &Columns.Strings {
		let _ = writeln!(Text, "\t{},", JSON_String(Value));
	}

	Text.push_str("];\n\n");

	Text.push_str("type DispatchGraphRowValues = readonly [\n");

	Text.push_str("\tKey: number,\n");

	Text.push_str("\tChannel: number,\n");

	Text.push_str("\tMethod: number,\n");

	Text.push_str("\tOrigins: readonly number[],\n");

	Text.push_str("\tOwner: number,\n");

	Text.push_str("\tRequest: number,\n");

	Text.push_str("\tResponse: number,\n");

	Text.push_str("\tHandler: number,\n");

	Text.push_str("\tSwallow: number,\n");

	Text.push_str("\tTimeout: number,\n");

	Text.push_str("];\n\n");

	Text.push_str(
		"const DispatchGraphRowValues: readonly DispatchGraphRowValues[] = [\n",
	);

	for Index in 0..Rows.len() {
		let _ = write!(
			Text,
			"\t[{}, {}, {}, [",
			Columns.Key[Index],
			Columns.Channel[Index],
			Columns.Method[Index],
		);

		for (Origin_Index, Origin) in Origin_Indices[Index].iter().enumerate() {
			if Origin_Index > 0 {
				Text.push_str(", ");
			}

			let _ = write!(Text, "{Origin}");
		}

		let _ = write!(
			Text,
			"], {}, {}, {}, {}, {}, {}],\n",
			Columns.Owner[Index],
			Columns.Request[Index],
			Columns.Response[Index],
			Columns.Handler[Index],
			Columns.Swallow[Index],
			Columns.Timeout[Index],
		);
	}

	Text.push_str("];\n\n");

	Text.push_str("const DecodeDispatchGraphRow = (Values: DispatchGraphRowValues): DispatchGraphRow => {\n");

	Text.push_str("\tconst [Key, Channel, Method, Origins, Owner, Request, Response, Handler, Swallow, Timeout] = Values;\n\n");

	Text.push_str("\treturn {\n");

	Text.push_str("\t\tKey: DispatchGraphStrings[Key]!,\n");

	Text.push_str("\t\tChannel: DispatchGraphStrings[Channel]!,\n");

	Text.push_str("\t\tMethod: DispatchGraphStrings[Method]!,\n");

	Text.push_str("\t\tOrigins: Origins.map((Each) => DispatchGraphStrings[Each]!),\n");

	Text.push_str("\t\tOwner: DispatchGraphStrings[Owner]!,\n");

	Text.push_str("\t\tRequest: DispatchGraphStrings[Request]!,\n");

	Text.push_str("\t\tResponse: DispatchGraphStrings[Response]!,\n");

	Text.push_str("\t\tHandler: DispatchGraphStrings[Handler]!,\n");

	Text.push_str("\t\tSwallow: DispatchGraphStrings[Swallow]!,\n");

	Text.push_str("\t\tTimeout: DispatchGraphStrings[Timeout]!,\n");

	Text.push_str("\t};\n");

	Text.push_str("};\n\n");

	Text.push_str("export const DispatchGraph: readonly DispatchGraphRow[] = DispatchGraphRowValues.map(DecodeDispatchGraphRow);\n");

	Text
}

/// One JSON string literal for the TypeScript projection.
fn JSON_String(Value:&str) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| String::from("\"\""))
}

/// Escape one Rust string literal body.
fn RustString(Text:&str) -> String {
	let mut Out = String::with_capacity(Text.len() + 2);

	Out.push('"');

	for Character in Text.chars() {
		match Character {
			'\\' => Out.push_str("\\\\"),

			'"' => Out.push_str("\\\""),

			'\n' => Out.push_str("\\n"),

			'\r' => Out.push_str("\\r"),

			'\t' => Out.push_str("\\t"),

			Other => Out.push(Other),
		}
	}

	Out.push('"');

	Out
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn EntryRow(ID:&str, Wire:&str, Kind:Kind) -> Entry {
		Entry {
			ID:ID.to_string(),

			Kind,

			Direction:Direction::ClientToHost,

			Wire:Wire::TauriIPC,

			Shape:ShapeRef::None(),

			Proxy:None,

			Handler:HandlerRef::New(
				Wire.to_string(),
				"Module::Sub".to_string(),
				"Fn".to_string(),
			),

			EffectClaim:None,

			ChannelID:None,

			Cancellation:Cancellation::None(),

			Priority:Priority::Enum::Normal,

			Owner:Plane::Tauri,

			Transports:vec![Wire::TauriIPC],
		}
	}

	#[test]
	fn Classifies_Origins_And_Refuses_An_Unknown_Route() {
		let Known = EntryRow(
			"IPC/configuration:get",
			"configuration:get",
			Kind::ChannelCall,
		);

		assert_eq!(
			Origins(&Known).expect("classified"),
			vec![String::from("CommonIPC")]
		);

		let Unknown = EntryRow("Mystery/route", "mystery", Kind::Request);

		let Error =
			Origins(&Unknown).expect_err("unclassified route is refused");

		assert!(
			Error.contains("unclassified route `Mystery/route`"),
			"{Error}"
		);
	}

	#[test]
	fn Swallow_Follows_The_Provider_Policy_Declaration() {
		assert_eq!(Swallow("statusbar:set"), "SWALLOW:Wind");

		assert_eq!(Swallow("telemetry:event"), "DISCARD:Wind");

		assert_eq!(Swallow("file:read"), "SWALLOW:Mountain");

		assert_eq!(Swallow("cocoon:request"), "PASSTHROUGH");
	}

	#[test]
	fn Swallow_Policy_Rows_Carry_The_Single_Declaration() {
		let Model = crate::Transport::Project::Model::Struct {
			Entries:Vec::new(),

			Channels:Vec::new(),

			Classified:Vec::new(),
		};

		let Rows = Fn(&Model).expect("policy rows derive");

		assert_eq!(
			Rows.len(),
			Common::IPC::Channel::Route::Swallow.len(),
			"one policy row per declaration row"
		);

		let Row = Rows
			.iter()
			.find(|Each| Each.Key == "Swallow/statusbar:set")
			.expect("statusbar policy row");

		assert_eq!(Row.Origins, vec![String::from("SwallowPolicy")]);

		assert_eq!(Row.Swallow, "SWALLOW:Wind");
	}

	#[test]
	fn Emits_Only_SkyEvent_And_Swallow_Policy_Rows() {
		let Model = crate::Transport::Project::Model::Struct {
			Entries:vec![
				EntryRow(
					"SkyEvent/sky://demo/changed",
					"sky://demo/changed",
					Kind::Event,
				),
				EntryRow(
					"IPC/configuration:get",
					"configuration:get",
					Kind::ChannelCall,
				),
			],

			Channels:Vec::new(),

			Classified:Vec::new(),
		};

		let Rows = Fn(&Model).expect("dispatch rows derive");

		assert_eq!(
			Rows.len(),
			1 + Common::IPC::Channel::Route::Swallow.len(),
			"only the SkyEvent row and the Swallow policy rows are emitted"
		);

		let Sky = Rows
			.iter()
			.find(|Each| Each.Key == "SkyEvent/sky://demo/changed")
			.expect("SkyEvent row");

		assert_eq!(Sky.Method, "sky://demo/changed");

		assert_eq!(Sky.Swallow, "PASSTHROUGH");

		assert_eq!(Sky.Timeout, "NoReply");

		assert!(
			!Rows.iter().any(|Each| Each.Key == "IPC/configuration:get"),
			"non-SkyEvent manifest entries are not duplicated in the dispatch graph"
		);

		let Bad = crate::Transport::Project::Model::Struct {
			Entries:vec![EntryRow(
				"Mystery/route",
				"mystery",
				Kind::Request,
			)],

			Channels:Vec::new(),

			Classified:Vec::new(),
		};

		assert!(
			Fn(&Bad).is_err(),
			"unclassified routes are refused even when they are not emitted"
		);
	}

	#[test]
	fn Timeout_Class_Is_Derived_From_Cancellation_And_Kind() {
		let mut Request = EntryRow("Handler/x", "x", Kind::Request);

		assert_eq!(Timeout(&Request), "BoundedRequest");

		Request.Cancellation = Cancellation::Operation("x:cancel");

		assert_eq!(Timeout(&Request), "Cancellable");

		let EventRow = EntryRow("SkyEvent/x", "x", Kind::Event);

		assert_eq!(Timeout(&EventRow), "NoReply");
	}

	#[test]
	fn Renders_Rust_And_TypeScript_Projections() {
		let Row = Row {
			Key:String::from("IPC/a:b"),

			Channel:String::from("IPC/a"),

			Method:String::from("a:b"),

			Origins:vec![String::from("CommonIPC")],

			Owner:String::from("Tauri"),

			Request:String::from("None"),

			Response:String::from("Reply"),

			Handler:String::from("Module::Sub::Fn"),

			Swallow:String::from("PASSTHROUGH"),

			Timeout:String::from("BoundedRequest"),
		};

		let Rust = RenderRust(std::slice::from_ref(&Row));

		syn::parse_file(&Rust).expect("generated Rust parses");

		assert!(Rust.contains("pub const COUNT: usize = 1usize;"));

		assert!(Rust.contains("const STRINGS: &[&str]"));

		assert!(Rust.contains("\"IPC/a:b\""));

		assert!(Rust.contains("pub const ROWS: &[Row] = &Build_Rows();"));

		assert!(Rust.contains("const ORIGIN_STRINGS: &[&str] = &["));

		assert!(Rust.contains("const ORIGIN_INDICES: &[u16] = &["));

		assert!(Rust.contains(
			"const fn Build_Origins() -> [&'static str; 1] {"
		));

		assert!(Rust.contains(
			"const ORIGINS_ARRAY: [&'static str; 1] = Build_Origins();"
		));

		assert!(Rust.contains("static ORIGINS: &[&str] = &ORIGINS_ARRAY;"));

		assert!(!Rust.contains("static ORIGINS: &[&str] = &[\n\t\""));

		assert!(
			Rust.contains("ORIGINS.split_at(Start).1.split_at(End - Start).0"),
			"Origin_Slice must slice with const split_at"
		);

		assert!(
			!Rust.contains("&ORIGINS["),
			"Origin_Slice must not range-index ORIGINS in a const fn"
		);

		let Ts = RenderTs(std::slice::from_ref(&Row));

		assert!(Ts.contains(
			"const DispatchGraphStrings: readonly string[] = ["
		));

		assert!(Ts.contains("\tKey: number,"));

		assert!(Ts.contains(
			"const DispatchGraphRowValues: readonly DispatchGraphRowValues[] = ["
		));

		assert!(Ts.contains(
			"export const DispatchGraph: readonly DispatchGraphRow[] = DispatchGraphRowValues.map(DecodeDispatchGraphRow);"
		));

		assert!(Ts.contains("\"IPC/a:b\""));
	}

	#[test]
	fn Renders_TypeScript_Compact_Indices_For_Multiple_Origins() {
		let First = Row {
			Key:String::from("IPC/a:b"),

			Channel:String::from("IPC/a"),

			Method:String::from("a:b"),

			Origins:vec![String::from("CommonIPC")],

			Owner:String::from("Tauri"),

			Request:String::from("None"),

			Response:String::from("Reply"),

			Handler:String::from("Module::Sub::Fn"),

			Swallow:String::from("PASSTHROUGH"),

			Timeout:String::from("BoundedRequest"),
		};

		let Second = Row {
			Key:String::from("SkyEvent/x"),

			Channel:String::new(),

			Method:String::from("x"),

			Origins:vec![String::from("SkyEvent"), String::from("EffectClaim")],

			Owner:String::from("Wind"),

			Request:String::from("None"),

			Response:String::from("None"),

			Handler:String::from("Sky::Emit"),

			Swallow:String::from("PASSTHROUGH"),

			Timeout:String::from("NoReply"),
		};

		let Ts = RenderTs(&[First, Second]);

		assert!(Ts.contains("\t\"IPC/a:b\","));

		assert!(Ts.contains("\t\"SkyEvent/x\","));

		assert!(Ts.contains("\t[1, 2, 3, [15], 4, 5, 6, 7, 8, 9],"));

		assert!(Ts.contains("\t[10, 0, 11, [16, 17], 12, 5, 5, 13, 8, 14],"));

		assert!(Ts.contains(
			"\t\tOrigins: Origins.map((Each) => DispatchGraphStrings[Each]!),"
		));
	}
}

use std::fmt::Write as _;

use bbtree::unsync::BBTreeMap;
use Common::{
	IPC::Channel::Priority,
	Transport::Manifest::Entry::{
		Cancellation,
		Direction,
		Entry,
		HandlerRef,
		Kind,
		Plane,
		ShapeRef,
		ShapeSource,
		Wire,
	},
};
