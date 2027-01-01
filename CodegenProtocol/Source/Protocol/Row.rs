//! # CodegenProtocol::Protocol::Row: the derived ExtHostRPC row shapes and identifier rules
//!
//! ## Contract
//!
//! - `HandlerRow`: one resolved `ExtHostRPC/<Shape>` handler row (`Surface`,
//!   `Shape`, `Side`, `Tile`, `Match`, `Provider`, `State`).
//! - `MethodRow`: one resolved `ExtHostRPC/<Shape>/$<method>` row (`Surface`,
//!   `Shape`, `Method`, `Side`).
//! - `DispatchRow`: one resolved `MainThread*Shape` dispatch row (`Surface`,
//!   `Shape`, `Method`).
//! - `GapRow`: one resolved `MainThread*Shape` gap row (`Surface`, `Shape`,
//!   `Reason`).
//! - `Side_Of(<Shape>) -> &'static str`: derives `MainThread` from a
//!   `MainThread*` shape, `ExtHost` from an `ExtHost*` or `IExtHost*` shape and
//!   `Other` otherwise.
//! - `Valid_Identifier` / `Valid_Method`: whether a text is a proto identifier
//!   and whether it is an exact `$` method name.
//!
//! ## Limits
//!
//! - Pure row shapes and predicates; derivation lives in
//!   `CodegenProtocol::Protocol::Rows`.

/// One resolved `ExtHostRPC/<Shape>` handler row.
#[derive(Clone)]
pub struct HandlerRow {
	/// Exact surface name (`ExtHostRPC/<Shape>`).
	pub Surface: String,

	/// Shape segment after `ExtHostRPC/`.
	pub Shape: String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub Side: String,

	/// Tile id.
	pub Tile: String,

	/// Match kind.
	pub Match: String,

	/// Dispatch provider.
	pub Provider: String,

	/// Row state.
	pub State: String,
}

/// One resolved `ExtHostRPC/<Shape>/$<method>` row.
#[derive(Clone)]
pub struct MethodRow {
	/// Exact method surface name.
	pub Surface: String,

	/// Shape segment after `ExtHostRPC/`.
	pub Shape: String,

	/// Exact `$` method name.
	pub Method: String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub Side: String,
}

/// One resolved `MainThread*Shape` dispatch row.
#[derive(Clone)]
pub struct DispatchRow {
	/// Exact method surface name.
	pub Surface: String,

	/// `MainThread*Shape` interface name.
	pub Shape: String,

	/// Exact `$` method name.
	pub Method: String,
}

/// One resolved `MainThread*Shape` gap row with no dispatch rows.
#[derive(Clone)]
pub struct GapRow {
	/// Exact shape surface name (`ExtHostRPC/<Shape>`).
	pub Surface: String,

	/// `MainThread*Shape` interface name.
	pub Shape: String,

	/// Explicit gap reason (`EmptyShapeMethods`, `MissingShapeMethods` or
	/// `NoDispatchRows`).
	pub Reason: String,
}

/// Derives the side from a shape name prefix.
pub fn Side_Of(Shape: &str) -> &'static str {
	if Shape.starts_with("MainThread") {
		"MainThread"
	} else if Shape.starts_with("ExtHost") || Shape.starts_with("IExtHost") {
		"ExtHost"
	} else {
		"Other"
	}
}

/// Whether `Text` is a proto identifier: leading letter/underscore, then
/// alphanumerics/underscores.
pub fn Valid_Identifier(Text: &str) -> bool {
	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')
				&& Chars.all(|Each| Each.is_ascii_alphanumeric() || Each == '_')
		},

		None => false,
	}
}

/// Whether `Text` is an exact `$` method name.
pub fn Valid_Method(Text: &str) -> bool {
	match Text.strip_prefix('$') {
		Some(Rest) => !Rest.is_empty() && Valid_Identifier(Rest),

		None => false,
	}
}

/// Validates one HandlerRow row: Surface is required.
pub fn Validate_HandlerRow(Body: &HandlerRow) -> Result<(), String> {
	if Body.Surface.trim().is_empty() {
		return Err(String::from(
			"CodegenProtocolHandlerRow: Surface is required",
		));
	}

	Ok(())
}

// Canonical CodegenProtocolHandlerRow Container kind (`Body = HandlerRow`).
Carrier::Define_Container_Kind!(
	HandlerRowKind,
	"CodegenProtocolHandlerRow",
	HandlerRow,
	Columns =
		["Surface", "Shape", "Side", "Tile", "Match", "Provider", "State"],
	Validate = Validate_HandlerRow
);

/// Canonical Container row for one HandlerRow.
pub type HandlerRowContainer = Carrier::Row<HandlerRowKind>;

impl HandlerRow {
	/// Wraps this HandlerRow row as one canonical Container row.
	pub fn As_Container(&self) -> HandlerRowContainer {
		HandlerRowContainer::From_Body(
			format!("CodegenProtocolHandlerRow:{}", self.Surface),
			self.clone(),
		)
	}
}

/// Validates one MethodRow row: Method is required.
pub fn Validate_MethodRow(Body: &MethodRow) -> Result<(), String> {
	if Body.Method.trim().is_empty() {
		return Err(String::from(
			"CodegenProtocolMethodRow: Method is required",
		));
	}

	Ok(())
}

// Canonical CodegenProtocolMethodRow Container kind (`Body = MethodRow`).
Carrier::Define_Container_Kind!(
	MethodRowKind,
	"CodegenProtocolMethodRow",
	MethodRow,
	Columns = ["Surface", "Shape", "Method", "Side"],
	Validate = Validate_MethodRow
);

/// Canonical Container row for one MethodRow.
pub type MethodRowContainer = Carrier::Row<MethodRowKind>;

impl MethodRow {
	/// Wraps this MethodRow row as one canonical Container row.
	pub fn As_Container(&self) -> MethodRowContainer {
		MethodRowContainer::From_Body(
			format!("CodegenProtocolMethodRow:{}", self.Method),
			self.clone(),
		)
	}
}

/// Validates one DispatchRow row: Method is required.
pub fn Validate_DispatchRow(Body: &DispatchRow) -> Result<(), String> {
	if Body.Method.trim().is_empty() {
		return Err(String::from(
			"CodegenProtocolDispatchRow: Method is required",
		));
	}

	Ok(())
}

// Canonical CodegenProtocolDispatchRow Container kind (`Body = DispatchRow`).
Carrier::Define_Container_Kind!(
	DispatchRowKind,
	"CodegenProtocolDispatchRow",
	DispatchRow,
	Columns = ["Surface", "Shape", "Method"],
	Validate = Validate_DispatchRow
);

/// Canonical Container row for one DispatchRow.
pub type DispatchRowContainer = Carrier::Row<DispatchRowKind>;

impl DispatchRow {
	/// Wraps this DispatchRow row as one canonical Container row.
	pub fn As_Container(&self) -> DispatchRowContainer {
		DispatchRowContainer::From_Body(
			format!("CodegenProtocolDispatchRow:{}", self.Method),
			self.clone(),
		)
	}
}

/// Validates one GapRow row: Reason is required.
pub fn Validate_GapRow(Body: &GapRow) -> Result<(), String> {
	if Body.Reason.trim().is_empty() {
		return Err(String::from("CodegenProtocolGapRow: Reason is required"));
	}

	Ok(())
}

// Canonical CodegenProtocolGapRow Container kind (`Body = GapRow`).
Carrier::Define_Container_Kind!(
	GapRowKind,
	"CodegenProtocolGapRow",
	GapRow,
	Columns = ["Surface", "Shape", "Reason"],
	Validate = Validate_GapRow
);

/// Canonical Container row for one GapRow.
pub type GapRowContainer = Carrier::Row<GapRowKind>;

impl GapRow {
	/// Wraps this GapRow row as one canonical Container row.
	pub fn As_Container(&self) -> GapRowContainer {
		GapRowContainer::From_Body(
			format!("CodegenProtocolGapRow:{}", self.Reason),
			self.clone(),
		)
	}
}
