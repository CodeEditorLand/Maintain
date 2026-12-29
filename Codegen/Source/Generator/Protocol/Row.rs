//! # Codegen::Generator::Protocol::Row: the derived ExtHostRPC row shapes and identifier rules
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
//!   `Codegen::Generator::Protocol::Rows`.

/// One resolved `ExtHostRPC/<Shape>` handler row.
#[derive(Clone)]
pub struct HandlerRow {
	/// Exact surface name (`ExtHostRPC/<Shape>`).
	pub Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	pub Shape:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub Side:String,

	/// Tile id.
	pub Tile:String,

	/// Match kind.
	pub Match:String,

	/// Dispatch provider.
	pub Provider:String,

	/// Row state.
	pub State:String,
}

/// One resolved `ExtHostRPC/<Shape>/$<method>` row.
#[derive(Clone)]
pub struct MethodRow {
	/// Exact method surface name.
	pub Surface:String,

	/// Shape segment after `ExtHostRPC/`.
	pub Shape:String,

	/// Exact `$` method name.
	pub Method:String,

	/// Derived side (`MainThread`, `ExtHost` or `Other`).
	pub Side:String,
}

/// One resolved `MainThread*Shape` dispatch row.
#[derive(Clone)]
pub struct DispatchRow {
	/// Exact method surface name.
	pub Surface:String,

	/// `MainThread*Shape` interface name.
	pub Shape:String,

	/// Exact `$` method name.
	pub Method:String,
}

/// One resolved `MainThread*Shape` gap row with no dispatch rows.
#[derive(Clone)]
pub struct GapRow {
	/// Exact shape surface name (`ExtHostRPC/<Shape>`).
	pub Surface:String,

	/// `MainThread*Shape` interface name.
	pub Shape:String,

	/// Explicit gap reason (`EmptyShapeMethods`, `MissingShapeMethods` or
	/// `NoDispatchRows`).
	pub Reason:String,
}

/// Derives the side from a shape name prefix.
pub fn Side_Of(Shape:&str) -> &'static str {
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
pub fn Valid_Identifier(Text:&str) -> bool {
	let mut Chars = Text.chars();

	match Chars.next() {
		Some(First) => {
			(First.is_ascii_alphabetic() || First == '_')
				&& Chars.all(|Each| {
					Each.is_ascii_alphanumeric() || Each == '_'
				})
		},

		None => false,
	}
}

/// Whether `Text` is an exact `$` method name.
pub fn Valid_Method(Text:&str) -> bool {
	match Text.strip_prefix('$') {
		Some(Rest) => !Rest.is_empty() && Valid_Identifier(Rest),

		None => false,
	}
}

