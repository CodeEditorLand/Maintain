//! # CodegenSync::Sync::Vocabulary::WireOwner::Render: render the per-wire owner and stock-channel tables
//!
//! ## Contract
//!
//! - `Fn(Owners:&super::Rows) -> String`: render the `WIRE_OWNERS` table
//!   (`Wire`, `Class`, `Detail`) and the `STOCK_CHANNELS` table (`Channel`,
//!   `Disposition`, `Target`, `Reason`) as typed Rust tables appended to the
//!   generated `HandlerRegistry.rs`, with one shared string pool per table and
//!   `u16` packed columns decoded by a `const fn` builder.
//! - `MUST NOT` write; the Handler renderer owns the artefact text.

/// Render the per-wire owner and stock-channel tables.
pub fn Fn(Owners:&super::Rows) -> String {
	let mut Text = String::new();

	Text.push_str("\n/// Per-wire IPC owner classification: one row per Common IPC wire.\n");

	let _ = write!(
		Text,
		"pub const WIRE_OWNER_COUNT: usize = {}usize;\n\n",
		Owners.Wires.len()
	);

	Text.push_str("/// One per-wire IPC owner row.\n#[allow(non_snake_case)]\n#[derive(Clone, Copy, Debug)]\npub struct WireOwner {\n");

	Text.push_str("\t/// The Common IPC wire string.\n\tpub Wire: &'static str,\n\n");

	Text.push_str("\t/// The owner class (`MountainHandler`, `MountainPrefixArm`, `NodeTier`, `CocoonBridge`, `Disabled` or `Unimplemented`).\n\tpub Class: &'static str,\n\n");

	Text.push_str("\t/// The owning handler, prefix arm, tier gate or bridge evidence; the typed disable reason for a `Disabled` row.\n\tpub Detail: &'static str,\n}\n\n");

	let mut Pool:Vec<String> = Vec::new();

	let mut Wires:Vec<u16> = Vec::with_capacity(Owners.Wires.len());

	let mut Classes:Vec<u16> = Vec::with_capacity(Owners.Wires.len());

	let mut Details:Vec<u16> = Vec::with_capacity(Owners.Wires.len());

	for Row in &Owners.Wires {
		Wires.push(Intern(&mut Pool, &Row.Wire));

		Classes.push(Intern(&mut Pool, Row.Class));

		Details.push(Intern(&mut Pool, &Row.Detail));
	}

	Push_Pool(&mut Text, "WIRE_OWNER_STRINGS", &Pool);

	Push_Column(&mut Text, "WIRE_OWNER_WIRE", &Wires);

	Push_Column(&mut Text, "WIRE_OWNER_CLASS", &Classes);

	Push_Column(&mut Text, "WIRE_OWNER_DETAIL", &Details);

	Text.push_str("const fn Wire_Owner_Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Count = Owners.Wires.len();

	let _ = write!(
		Text,
		"const fn Build_Wire_Owners() -> [WireOwner; {Count}] {{\n\tlet mut Rows: [WireOwner; {Count}] = [WireOwner {{\n\t\tWire: \"\",\n\t\tClass: \"\",\n\t\tDetail: \"\",\n\t}}; {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tRows[Index] = WireOwner {{\n\t\t\tWire: Wire_Owner_Text(WIRE_OWNER_STRINGS, WIRE_OWNER_WIRE, Index),\n\t\t\tClass: Wire_Owner_Text(WIRE_OWNER_STRINGS, WIRE_OWNER_CLASS, Index),\n\t\t\tDetail: Wire_Owner_Text(WIRE_OWNER_STRINGS, WIRE_OWNER_DETAIL, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Text.push_str("/// Every per-wire IPC owner row, in registry order.\npub const WIRE_OWNERS: &[WireOwner] = &Build_Wire_Owners();\n\n");

	Text.push_str("/// Stock main-process channel mapping: one row per distinct Rest channel id.\n");

	let _ = write!(
		Text,
		"pub const STOCK_CHANNEL_COUNT: usize = {}usize;\n\n",
		Owners.Stock.len()
	);

	Text.push_str("/// One stock main-process channel mapping row.\n#[allow(non_snake_case)]\n#[derive(Clone, Copy, Debug)]\npub struct StockChannel {\n");

	Text.push_str("\t/// The upstream `registerChannel` channel id.\n\tpub Channel: &'static str,\n\n");

	Text.push_str("\t/// `Mapped` or `Disabled`.\n\tpub Disposition: &'static str,\n\n");

	Text.push_str("\t/// The Land wire domain or alias target for a `Mapped` row, empty otherwise.\n\tpub Target: &'static str,\n\n");

	Text.push_str("\t/// The typed disable reason for a `Disabled` row, empty otherwise.\n\tpub Reason: &'static str,\n}\n\n");

	let mut Pool:Vec<String> = Vec::new();

	let mut Channels:Vec<u16> = Vec::with_capacity(Owners.Stock.len());

	let mut Dispositions:Vec<u16> = Vec::with_capacity(Owners.Stock.len());

	let mut Targets:Vec<u16> = Vec::with_capacity(Owners.Stock.len());

	let mut Reasons:Vec<u16> = Vec::with_capacity(Owners.Stock.len());

	for Row in &Owners.Stock {
		Channels.push(Intern(&mut Pool, &Row.Channel));

		Dispositions.push(Intern(&mut Pool, Row.Disposition));

		Targets.push(Intern(&mut Pool, &Row.Target));

		Reasons.push(Intern(&mut Pool, &Row.Reason));
	}

	Push_Pool(&mut Text, "STOCK_CHANNEL_STRINGS", &Pool);

	Push_Column(&mut Text, "STOCK_CHANNEL_CHANNEL", &Channels);

	Push_Column(&mut Text, "STOCK_CHANNEL_DISPOSITION", &Dispositions);

	Push_Column(&mut Text, "STOCK_CHANNEL_TARGET", &Targets);

	Push_Column(&mut Text, "STOCK_CHANNEL_REASON", &Reasons);

	Text.push_str("const fn Stock_Channel_Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Count = Owners.Stock.len();

	let _ = write!(
		Text,
		"const fn Build_Stock_Channels() -> [StockChannel; {Count}] {{\n\tlet mut Rows: [StockChannel; {Count}] = [StockChannel {{\n\t\tChannel: \"\",\n\t\tDisposition: \"\",\n\t\tTarget: \"\",\n\t\tReason: \"\",\n\t}}; {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tRows[Index] = StockChannel {{\n\t\t\tChannel: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_CHANNEL, Index),\n\t\t\tDisposition: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_DISPOSITION, Index),\n\t\t\tTarget: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_TARGET, Index),\n\t\t\tReason: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_REASON, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Text.push_str("/// Every stock main-process channel mapping row, sorted by channel.\npub const STOCK_CHANNELS: &[StockChannel] = &Build_Stock_Channels();\n\n");

	Text.push_str("/// Upstream nativeHost method ownership: one row per ICommonNativeHostService method.\n");

	let _ = write!(
		Text,
		"pub const NATIVE_HOST_METHOD_COUNT: usize = {}usize;\n\n",
		Owners.NativeHost.len()
	);

	Text.push_str("/// One upstream nativeHost method owner row.\n#[allow(non_snake_case)]\n#[derive(Clone, Copy, Debug)]\npub struct NativeHostMethod {\n");

	Text.push_str("\t/// The nativeHost wire string (`nativeHost:<method>`).\n\tpub Wire: &'static str,\n\n");

	Text.push_str("\t/// The upstream ICommonNativeHostService method name.\n\tpub Method: &'static str,\n\n");

	Text.push_str("\t/// The owner class (MountainHandler when NativeHost::Router routes the wire, else Unimplemented).\n\tpub Class: &'static str,\n\n");

	Text.push_str("\t/// The owning router evidence.\n\tpub Detail: &'static str,\n}\n\n");

	let mut Pool:Vec<String> = Vec::new();

	let mut Wires:Vec<u16> = Vec::with_capacity(Owners.NativeHost.len());

	let mut Methods:Vec<u16> = Vec::with_capacity(Owners.NativeHost.len());

	let mut Classes:Vec<u16> = Vec::with_capacity(Owners.NativeHost.len());

	let mut Details:Vec<u16> = Vec::with_capacity(Owners.NativeHost.len());

	for Row in &Owners.NativeHost {
		Wires.push(Intern(&mut Pool, &Row.Wire));

		Methods.push(Intern(&mut Pool, &Row.Method));

		Classes.push(Intern(&mut Pool, Row.Class));

		Details.push(Intern(&mut Pool, &Row.Detail));
	}

	Push_Pool(&mut Text, "NATIVE_HOST_STRINGS", &Pool);

	Push_Column(&mut Text, "NATIVE_HOST_WIRE", &Wires);

	Push_Column(&mut Text, "NATIVE_HOST_METHOD", &Methods);

	Push_Column(&mut Text, "NATIVE_HOST_CLASS", &Classes);

	Push_Column(&mut Text, "NATIVE_HOST_DETAIL", &Details);

	Text.push_str("const fn Native_Host_Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Count = Owners.NativeHost.len();

	let _ = write!(
		Text,
		"const fn Build_Native_Host_Methods() -> [NativeHostMethod; {Count}] {{\n\tlet mut Rows: [NativeHostMethod; {Count}] = [NativeHostMethod {{\n\t\tWire: \"\",\n\t\tMethod: \"\",\n\t\tClass: \"\",\n\t\tDetail: \"\",\n\t}}; {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tRows[Index] = NativeHostMethod {{\n\t\t\tWire: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_WIRE, Index),\n\t\t\tMethod: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_METHOD, Index),\n\t\t\tClass: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_CLASS, Index),\n\t\t\tDetail: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_DETAIL, Index),\n\t\t}};\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n\n"
	);

	Text.push_str("/// Every upstream nativeHost method owner row, sorted by method.\npub const NATIVE_HOST_METHODS: &[NativeHostMethod] = &Build_Native_Host_Methods();\n\n");

	Text.push_str("/// State-changing notification methods (derived from the GenericNotification dispatcher result signatures and the generated RPC method facts).\npub const STATE_CHANGING_NOTIFICATIONS: &[&str] = &[\n");

	for Row in &Owners.Notifications {
		let _ = writeln!(Text, "\t{},", Rust_String(&Row.Method));
	}

	Text.push_str("];\n");

	Text
}

/// Append one shared string pool declaration.
fn Push_Pool(Text:&mut String, Name:&str, Pool:&[String]) {
	let _ = write!(Text, "/// Shared {} pool.\nconst {}: &[&'static str] = &[\n", Name.replace('_', " ").to_lowercase(), Name);

	for Value in Pool {
		let _ = write!(Text, "\t{},\n", Rust_String(Value));
	}

	Text.push_str("];\n\n");
}

/// Append one packed `u16` column declaration.
fn Push_Column(Text:&mut String, Name:&str, Values:&[u16]) {
	let _ = write!(Text, "/// Packed column {Name} in row order.\nconst {Name}: &[u16] = &[\n");

	for Chunk in Values.chunks(16) {
		let Line:Vec<String> = Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Text, "\t{},", Line.join(", "));
	}

	Text.push_str("];\n\n");
}

/// Quote and escape one Rust string literal.
fn Rust_String(Text:&str) -> String {
	format!("\"{}\"", Hosted::Escape::Rust::Fn(Text))
}

/// Intern one string into the shared pool and return its `u16` index.
fn Intern(Pool:&mut Vec<String>, Value:&str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Value) {
		return Index as u16;
	}

	Pool.push(Value.to_string());

	(Pool.len() - 1) as u16
}

use std::fmt::Write as _;
