//! # CodegenSync::Sync::Vocabulary::WireOwner::Render: render the per-wire owner and stock-channel tables
//!
//! ## Contract
//!
//! - `Fn(Owners:&super::Rows) -> String`: render the `WIRE_OWNERS` table
//!   (`Wire`, `Class`, `Detail`), the `STOCK_CHANNELS` table (`Channel`,
//!   `Disposition`, `Target`, `Reason`), the `NATIVE_HOST_METHODS` table and
//!   `STATE_CHANGING_NOTIFICATIONS` as typed Rust tables appended to the
//!   generated `HandlerRegistry.rs`, built as `quote!` tokens with one shared
//!   `STRINGS` pool per table and packed `u16` columns decoded by a `const fn`
//!   builder (`Hosted::Code::Pool`), then formatted through
//!   `Hosted::Code::Pretty`.
//! - `MUST NOT` write; the Handler renderer owns the artefact text.

/// Render the per-wire owner and stock-channel tables.
pub fn Fn(Owners: &super::Rows) -> String {
	let mut Wire_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Wires: Vec<u16> = Vec::new();

	let mut Classes: Vec<u16> = Vec::new();

	let mut Details: Vec<u16> = Vec::new();

	for Row in &Owners.Wires {
		Wires.push(Wire_Pool.Intern(&Row.Wire));

		Classes.push(Wire_Pool.Intern(Row.Class));

		Details.push(Wire_Pool.Intern(&Row.Detail));
	}

	let mut Stock_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Channels: Vec<u16> = Vec::new();

	let mut Dispositions: Vec<u16> = Vec::new();

	let mut Targets: Vec<u16> = Vec::new();

	let mut Reasons: Vec<u16> = Vec::new();

	for Row in &Owners.Stock {
		Channels.push(Stock_Pool.Intern(&Row.Channel));

		Dispositions.push(Stock_Pool.Intern(Row.Disposition));

		Targets.push(Stock_Pool.Intern(&Row.Target));

		Reasons.push(Stock_Pool.Intern(&Row.Reason));
	}

	let mut Native_Pool = Hosted::Code::Pool::Pool::Empty();

	let mut Native_Wires: Vec<u16> = Vec::new();

	let mut Methods: Vec<u16> = Vec::new();

	let mut Native_Classes: Vec<u16> = Vec::new();

	let mut Native_Details: Vec<u16> = Vec::new();

	for Row in &Owners.NativeHost {
		Native_Wires.push(Native_Pool.Intern(&Row.Wire));

		Methods.push(Native_Pool.Intern(&Row.Method));

		Native_Classes.push(Native_Pool.Intern(Row.Class));

		Native_Details.push(Native_Pool.Intern(&Row.Detail));
	}

	let Notifications: Vec<String> = Owners
		.Notifications
		.iter()
		.map(|Row| Hosted::Code::Literal::Fn(&Row.Method))
		.collect();

	let Wire_Count = Owners.Wires.len();

	let Stock_Count = Owners.Stock.len();

	let Native_Count = Owners.NativeHost.len();

	let Wire_Strings = Wire_Pool.Render_Strings("WIRE_OWNER_STRINGS");

	let Wire_Columns = [
		Hosted::Code::Pool::Pool::Render_Column_u16("WIRE_OWNER_WIRE", &Wires),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"WIRE_OWNER_CLASS",
			&Classes,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"WIRE_OWNER_DETAIL",
			&Details,
		),
	];

	let Stock_Strings = Stock_Pool.Render_Strings("STOCK_CHANNEL_STRINGS");

	let Stock_Columns = [
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"STOCK_CHANNEL_CHANNEL",
			&Channels,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"STOCK_CHANNEL_DISPOSITION",
			&Dispositions,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"STOCK_CHANNEL_TARGET",
			&Targets,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"STOCK_CHANNEL_REASON",
			&Reasons,
		),
	];

	let Native_Strings = Native_Pool.Render_Strings("NATIVE_HOST_STRINGS");

	let Native_Columns = [
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"NATIVE_HOST_WIRE",
			&Native_Wires,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"NATIVE_HOST_METHOD",
			&Methods,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"NATIVE_HOST_CLASS",
			&Native_Classes,
		),
		Hosted::Code::Pool::Pool::Render_Column_u16(
			"NATIVE_HOST_DETAIL",
			&Native_Details,
		),
	];

	let Wire_Text = Hosted::Code::Pool::Pool::Render_Text_Fn("Wire_Owner_Text");

	let Stock_Text =
		Hosted::Code::Pool::Pool::Render_Text_Fn("Stock_Channel_Text");

	let Native_Text =
		Hosted::Code::Pool::Pool::Render_Text_Fn("Native_Host_Text");

	let Tokens = quote! {
		/// Per-wire IPC owner classification: one row per Common IPC wire.
		pub const WIRE_OWNER_COUNT:usize = #Wire_Count;

		/// One per-wire IPC owner row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct WireOwner {
			/// The Common IPC wire string.
			pub Wire:&'static str,

			/// The owner class (`MountainHandler`, `MountainPrefixArm`, `NodeTier`, `CocoonBridge`, `DiscardAck` or `Unimplemented`).
			pub Class:&'static str,

			/// The owning handler, prefix arm, tier gate or bridge evidence; the typed disable reason for a `Disabled` row.
			pub Detail:&'static str,
		}

		#Wire_Strings

		#(#Wire_Columns)*

		#Wire_Text

		const fn Build_Wire_Owners() -> [WireOwner; #Wire_Count] {
			let mut Rows:[WireOwner; #Wire_Count] = [WireOwner { Wire:"", Class:"", Detail:"" }; #Wire_Count];

			let mut Index = 0usize;

			while Index < #Wire_Count {
				Rows[Index] = WireOwner {
					Wire: Wire_Owner_Text(WIRE_OWNER_STRINGS, WIRE_OWNER_WIRE, Index),

					Class: Wire_Owner_Text(WIRE_OWNER_STRINGS, WIRE_OWNER_CLASS, Index),

					Detail: Wire_Owner_Text(WIRE_OWNER_STRINGS, WIRE_OWNER_DETAIL, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Every per-wire IPC owner row, in registry order.
		pub const WIRE_OWNERS:&[WireOwner] = &Build_Wire_Owners();

		/// Stock main-process channel mapping: one row per distinct Rest channel id.
		pub const STOCK_CHANNEL_COUNT:usize = #Stock_Count;

		/// One stock main-process channel mapping row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct StockChannel {
			/// The upstream `registerChannel` channel id.
			pub Channel:&'static str,

			/// `Mapped` or `Disabled`.
			pub Disposition:&'static str,

			/// The Land wire domain or alias target for a `Mapped` row, empty otherwise.
			pub Target:&'static str,

			/// The typed disable reason for a `Disabled` row, empty otherwise.
			pub Reason:&'static str,
		}

		#Stock_Strings

		#(#Stock_Columns)*

		#Stock_Text

		const fn Build_Stock_Channels() -> [StockChannel; #Stock_Count] {
			let mut Rows:[StockChannel; #Stock_Count] = [StockChannel { Channel:"", Disposition:"", Target:"", Reason:"" }; #Stock_Count];

			let mut Index = 0usize;

			while Index < #Stock_Count {
				Rows[Index] = StockChannel {
					Channel: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_CHANNEL, Index),

					Disposition: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_DISPOSITION, Index),

					Target: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_TARGET, Index),

					Reason: Stock_Channel_Text(STOCK_CHANNEL_STRINGS, STOCK_CHANNEL_REASON, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Every stock main-process channel mapping row, sorted by channel.
		pub const STOCK_CHANNELS:&[StockChannel] = &Build_Stock_Channels();

		/// Upstream nativeHost method ownership: one row per ICommonNativeHostService method.
		pub const NATIVE_HOST_METHOD_COUNT:usize = #Native_Count;

		/// One upstream nativeHost method owner row.
		#[allow(non_snake_case)]
		#[derive(Clone, Copy, Debug)]
		pub struct NativeHostMethod {
			/// The nativeHost wire string (`nativeHost:<method>`).
			pub Wire:&'static str,

			/// The upstream ICommonNativeHostService method name.
			pub Method:&'static str,

			/// The owner class (MountainHandler when NativeHost::Router routes the wire, else Unimplemented).
			pub Class:&'static str,

			/// The owning router evidence.
			pub Detail:&'static str,
		}

		#Native_Strings

		#(#Native_Columns)*

		#Native_Text

		const fn Build_Native_Host_Methods() -> [NativeHostMethod; #Native_Count] {
			let mut Rows:[NativeHostMethod; #Native_Count] = [NativeHostMethod { Wire:"", Method:"", Class:"", Detail:"" }; #Native_Count];

			let mut Index = 0usize;

			while Index < #Native_Count {
				Rows[Index] = NativeHostMethod {
					Wire: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_WIRE, Index),

					Method: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_METHOD, Index),

					Class: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_CLASS, Index),

					Detail: Native_Host_Text(NATIVE_HOST_STRINGS, NATIVE_HOST_DETAIL, Index),
				};

				Index += 1;
			}

			Rows
		}

		/// Every upstream nativeHost method owner row, sorted by method.
		pub const NATIVE_HOST_METHODS:&[NativeHostMethod] = &Build_Native_Host_Methods();

		/// State-changing notification methods (derived from the GenericNotification dispatcher result signatures and the generated RPC method facts).
		pub const STATE_CHANGING_NOTIFICATIONS:&[&str] = &[ #(#Notifications),* ];
	};

	Hosted::Code::Pretty::Fn(Tokens, "")
}

use quote::quote;
