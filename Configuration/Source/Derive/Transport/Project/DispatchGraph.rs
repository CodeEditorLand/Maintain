//! # Derive::Transport::Project::DispatchGraph: one typed dispatch row per transport entry
//!
//! ## Contract
//!
//! - `Fn(Model) -> Result<Vec<Row>, String>` projects every derived
//!   `Transport::Manifest::Entry` into one `Row`: stable `Key` (entry id),
//!   `Channel` (channel id or empty), `Method` (handler wire), sorted unique
//!   `Origins`, `Owner` (plane), `Request` (payload shape name, `Name:SchemaID`
//!   when a schema id is present, `None` when the entry carries no shape),
//!   `Response` (`Reply` for `Request`/`ChannelCall`, `None` otherwise),
//!   `Handler` (`Module::Function`), `Swallow` and `Timeout`.
//! - `Swallow` evaluates `Common::IPC::Channel::Route::Swallow::Const` in its
//!   declared order (first prefix match wins, trailing `*` ignored): `Native`
//!   -> `SWALLOW:<Owner>`, `Discard` -> `DISCARD:<Owner>`, no match ->
//!   `PASSTHROUGH`. This is the single provider-policy declaration, never a
//!   second table.
//! - The graph also carries one `Swallow/<pattern>` policy row per
//!   `Common::IPC::Channel::Route::Swallow::Const` row, with `Method` = the
//!   pattern, `Origins` = `["SwallowPolicy"]`, `Owner` = the policy owner and
//!   `Swallow` = the same label the manifest rows derive. The Wind and
//!   Mountain `SwallowMap` consumers read these rows instead of a second
//!   generated rule table.
//! - `Timeout` is a derived class, not a duration: `Cancellable` when the
//!   entry's cancellation policy is supported, `NoReply` for
//!   `Notification`/`Event`/`ChannelEvent`, `BoundedRequest` for
//!   `Request`/`ChannelCall`.
//! - `MUST` refuse an unclassified route: an entry whose id is not one of the
//!   five classified families (`IPC/`, `Handler/`, `SkyEvent/`, `Reverse/`,
//!   `Water/Dispatch/`) is an error, so the generator and the build gate fail
//!   instead of emitting a row without an origin (mechanism: `Origins` returns
//!   `Err`).
//! - Rows are sorted by `Key`; `RenderRust` and `RenderTs` emit the typed
//!   projections consumed by Mountain and Wind.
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
	let mut Rows:Vec<Row> = Vec::with_capacity(Model.Entries.len());

	for EntryRow in &Model.Entries {
		let Origins = Origins(EntryRow)?;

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

			Handler:String::from(
				"Common::IPC::Channel::Route::Swallow::Const",
			),

			Swallow:SwallowLabel(Kind, Owner),

			Timeout:String::from("NoReply"),
		});
	}

	Rows.sort_by(|Left, Right| Left.Key.cmp(&Right.Key));

	Ok(Rows)
}

/// The classified origin families of a manifest entry, or an error.
fn Origins(EntryRow:&Entry) -> Result<Vec<String>, String> {
	let Family = [
		("IPC/", "CommonIPC"),
		("Handler/", "HandlerRegistry"),
		("SkyEvent/", "SkyEvent"),
		("Reverse/", "Reverse"),
		("Water/Dispatch/", "WaterRPC"),
	]
	.iter()
	.find(|(Prefix, _)| EntryRow.ID.starts_with(Prefix));

	let Some((_, Origin)) = Family else {
		return Err(format!(
			"dispatch-graph: unclassified route `{}`: no origin family (expected IPC/, Handler/, SkyEvent/, Reverse/ or Water/Dispatch/)",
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

		ShapeSource::Water => Origins.push(String::from("WaterShape")),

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
		let Prefix = Pattern.strip_suffix('*').unwrap_or(Pattern);

		if !Method.starts_with(Prefix) {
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

/// Render the generated Rust dispatch projection.
pub fn RenderRust(Rows:&[Row]) -> String {
	let mut Text = String::new();

	Text.push_str("// Generated by Maintain Codegen Transport; do not edit.\n");
	Text.push_str("// One typed dispatch row per transport manifest entry, derived from Rest facts,\n");
	Text.push_str("// Element registries, EffectClaims, HandlerRegistry, Water/Vine RPC and reverse routes.\n");
	Text.push_str(
		"// Do not edit by hand; run `Maintain Codegen Transport`.\n\n",
	);
	Text.push_str(&format!("/// The number of generated dispatch rows.\npub const COUNT: usize = {}usize;\n\n", Rows.len()));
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
	Text.push_str(
		"/// Every dispatch row, sorted by Key.\npub const ROWS: &[Row] = &[\n",
	);

	for Each in Rows {
		let Origins:Vec<String> =
			Each.Origins.iter().map(|Origin| RustString(Origin)).collect();

		Text.push_str(&format!(
			"\tRow {{ Key: {}, Channel: {}, Method: {}, Origins: &[{}], Owner: {}, Request: {}, Response: {}, Handler: {}, Swallow: {}, Timeout: {} }},\n",
			RustString(&Each.Key),
			RustString(&Each.Channel),
			RustString(&Each.Method),
			Origins.join(", "),
			RustString(&Each.Owner),
			RustString(&Each.Request),
			RustString(&Each.Response),
			RustString(&Each.Handler),
			RustString(&Each.Swallow),
			RustString(&Each.Timeout),
		));
	}

	Text.push_str("];\n");

	Text
}

/// Render the generated TypeScript dispatch projection.
pub fn RenderTs(Rows:&[Row]) -> String {
	let mut Text = String::new();

	Text.push_str("// Generated by Maintain Codegen Transport; do not edit.\n");
	Text.push_str(
		"// One typed dispatch row per transport manifest entry; see\n",
	);
	Text.push_str("// Element/Mountain/Configuration/Generated/Transport/DispatchGraph.rs for the Rust projection.\n\n");
	Text.push_str("export interface DispatchGraphRow {\n");
	Text.push_str("\treadonly Key: string;\n\n\treadonly Channel: string;\n\n\treadonly Method: string;\n\n\treadonly Origins: readonly string[];\n\n\treadonly Owner: string;\n\n\treadonly Request: string;\n\n\treadonly Response: string;\n\n\treadonly Handler: string;\n\n\treadonly Swallow: string;\n\n\treadonly Timeout: string;\n}\n\n");
	Text.push_str(
		"export const DispatchGraph: readonly DispatchGraphRow[] = [\n",
	);

	for Each in Rows {
		let Json =
			serde_json::to_string(Each).unwrap_or_else(|_| String::from("{}"));

		Text.push_str(&format!("\t{Json},\n"));
	}

	Text.push_str("];\n");

	Text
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

	fn EntryRow(ID:&str, Wire:&str, Kind:Kind::Enum) -> Entry {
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
		let Model = crate::Derive::Transport::Project::Model::Struct {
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

		assert!(Rust.contains("Key: \"IPC/a:b\""));

		let Ts = RenderTs(std::slice::from_ref(&Row));

		assert!(Ts.contains(
			"export const DispatchGraph: readonly DispatchGraphRow[] = ["
		));

		assert!(Ts.contains("\"Key\":\"IPC/a:b\""));
	}
}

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
