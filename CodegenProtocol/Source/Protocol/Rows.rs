//! # CodegenProtocol::Protocol::Rows: derive the ExtHostRPC row set and digests from Upstream.VSCodeProtocol
//!
//! ## Contract
//!
//! - `ProtocolRows`: the derived handler, method, dispatch and gap rows plus
//!   their four digests.
//! - `Derive(<Facts>, <Policy>) -> Result<Struct, String>`: takes the upstream
//!   shape set as `Inventory.ShapeNames` union `ProxyOrder`, removes the
//!   policy's `ExcludedShapes`, emits one handler row per shape (side from the
//!   shape prefix, tile `<TilePrefix>/<Surface>`, match/state/provider from the
//!   policy), one method row per `$` method of each resolved shape in
//!   `Facts::Effective_Shape_Methods` (declared or inherited through upstream
//!   interface heritage), one dispatch row per `MainThread*Shape` method and
//!   one gap row per resolved `MainThread*Shape` without dispatch rows
//!   (`MissingShapeMethods`, `EmptyShapeMethods` or `NoDispatchRows`).
//! - `Digest_*`: deterministic SHA-256 hex digest over each table's `|`-joined
//!   cells in row order (`Handler` seven cells, `Method` four, `Dispatch`
//!   three, `Gap` three).
//! - Refuses an empty upstream shape set, a malformed shape or method
//!   identifier, a method surface that is not an `ExtHostRPC/<Shape>/$<method>`
//!   surface, an invalid or duplicate policy provider override and an unknown
//!   excluded shape as `Err(String)`.
//!
//! ## Limits
//!
//! - Rows come only from the typed upstream protocol fact and the typed policy;
//!   no probe ledger or generated module is read.
//! - Method rows exist only for resolved shapes; dispatch rows cover only
//!   `MainThread*Shape` methods; gap rows add no handlers or methods.

/// The derived ExtHostRPC row set and its digests.
#[derive(Clone)]
pub struct ProtocolRows {
	/// The `ExtHostRPC/<Shape>` handler rows, sorted by `Surface`.
	pub Handlers: Vec<HandlerRow>,

	/// The `ExtHostRPC/<Shape>/$<method>` method rows, sorted by `Surface`.
	pub Methods: Vec<MethodRow>,

	/// The `MainThread*Shape` dispatch rows, sorted by `Surface`.
	pub Dispatch: Vec<DispatchRow>,

	/// The `MainThread*Shape` gap rows, sorted by `Surface`.
	pub Gaps: Vec<GapRow>,

	/// The four table digests.
	pub Digests: Digests,
}

/// The four deterministic table digests.
#[derive(Clone)]
pub struct Digests {
	/// Digest over the handler rows.
	pub Handler: String,

	/// Digest over the method rows.
	pub Method: String,

	/// Digest over the dispatch rows.
	pub Dispatch: String,

	/// Digest over the gap rows.
	pub Gap: String,
}

/// Derive the ExtHostRPC row set and digests from the upstream protocol fact
/// and the typed policy.
///
/// # Errors
///
/// Returns a message when the policy is invalid, the upstream fact is empty or
/// a shape/method surface is malformed.
pub fn Derive(
	Facts: &Store::Upstream::VSCodeProtocol::Fact,

	Authored: &Policy::ProtocolPolicy,
) -> Result<ProtocolRows, String> {
	Validate_Policy(Authored)?;

	let mut Upstream_Shapes: BBTreeSet<String> = BBTreeSet::new();

	for Name in &Facts.Inventory.ShapeNames {
		Upstream_Shapes.insert(Name.clone());
	}

	for Each in &Facts.ProxyOrder {
		Upstream_Shapes.insert(Each.Name.clone());
	}

	if Upstream_Shapes.is_empty() {
		return Err(String::from(
			"protocol: the upstream VSCodeProtocol fact contains no ExtHostRPC shapes",
		));
	}

	let mut Shapes: BBTreeSet<String> = Upstream_Shapes.clone();

	for Excluded in Authored.ExcludedShapes {
		if !Upstream_Shapes.contains(*Excluded) {
			return Err(format!(
				"ProtocolPolicy.ExcludedShapes: shape `{Excluded}` is not declared by the upstream protocol fact"
			));
		}

		Shapes.remove(*Excluded);
	}

	let mut Providers: BBTreeMap<&str, &str> = BBTreeMap::new();

	for Each in Authored.ProviderOverrides {
		Providers.insert(Each.Surface, Each.Provider);
	}

	let mut Handlers: Vec<HandlerRow> = Vec::with_capacity(Shapes.len());

	let mut Handler_Surfaces: BBTreeSet<String> = BBTreeSet::new();

	for Shape in &Shapes {
		if !Valid_Identifier(Shape) {
			return Err(format!(
				"protocol: upstream shape `{Shape}` is not a valid RPC identifier"
			));
		}

		let Surface = format!("ExtHostRPC/{Shape}");

		let Provider = Providers
			.get(Surface.as_str())
			.copied()
			.unwrap_or(Authored.DefaultProvider);

		Handlers.push(HandlerRow {
			Surface: Surface.clone(),

			Shape: Shape.clone(),

			Side: Side_Of(Shape).to_string(),

			Tile: format!("{}/{}", Authored.TilePrefix, Surface),

			Match: Authored.DefaultMatch.to_string(),

			Provider: Provider.to_string(),

			State: Authored.DefaultState.to_string(),
		});

		Handler_Surfaces.insert(Surface);
	}

	for Each in Authored.ProviderOverrides {
		if !Handler_Surfaces.contains(Each.Surface) {
			return Err(format!(
				"ProtocolPolicy.ProviderOverrides: surface `{}` is not a derived ExtHostRPC handler",
				Each.Surface
			));
		}
	}

	let mut Methods: Vec<MethodRow> = Vec::new();

	let mut Dispatch: Vec<DispatchRow> = Vec::new();

	let mut Dispatched: BBTreeSet<String> = BBTreeSet::new();

	for Shape in &Shapes {
		let Side = Side_Of(Shape);

		let Names: BBTreeSet<String> = if Facts
			.Shapes
			.iter()
			.any(|Each| Each.Name.as_str() == Shape.as_str())
		{
			Facts
				.Effective_Shape_Methods(Shape)
				.into_iter()
				.map(|Each| Each.Method.clone())
				.collect()
		} else {
			Facts
				.Inventory
				.ShapeMethods
				.get(Shape)
				.cloned()
				.unwrap_or_default()
				.into_iter()
				.collect()
		};

		for Name in Names {
			if !Name.starts_with('$') {
				continue;
			}

			if !Valid_Method(&Name) {
				return Err(format!(
					"protocol: upstream method `{Name}` on shape `{Shape}` is not a valid $ method name"
				));
			}

			let Surface = format!("ExtHostRPC/{Shape}/{Name}");

			if Hosted::ExtHostRPC::Split::Fn(&Surface).is_none() {
				return Err(format!(
					"protocol: method surface `{Surface}` is not a valid ExtHostRPC method surface"
				));
			}

			Methods.push(MethodRow {
				Surface: Surface.clone(),

				Shape: Shape.clone(),

				Method: Name.clone(),

				Side: Side.to_string(),
			});

			if Shape.starts_with("MainThread") {
				Dispatch.push(DispatchRow {
					Surface: Surface.clone(),

					Shape: Shape.clone(),

					Method: Name,
				});

				Dispatched.insert(Shape.clone());
			}
		}
	}

	let mut Gaps: Vec<GapRow> = Vec::new();

	for Handler in &Handlers {
		if !Handler.Shape.starts_with("MainThread")
			|| Dispatched.contains(&Handler.Shape)
		{
			continue;
		}

		let Reason = match Facts.Inventory.ShapeMethods.get(&Handler.Shape) {
			None => "MissingShapeMethods",

			Some(List) if List.is_empty() => "EmptyShapeMethods",

			Some(_) => "NoDispatchRows",
		};

		Gaps.push(GapRow {
			Surface: Handler.Surface.clone(),

			Shape: Handler.Shape.clone(),

			Reason: Reason.to_string(),
		});
	}

	let Digests = Digests {
		Handler: Digest_Handlers(&Handlers),

		Method: Digest_Methods(&Methods),

		Dispatch: Digest_Dispatch(&Dispatch),

		Gap: Digest_Gaps(&Gaps),
	};

	Ok(ProtocolRows { Handlers, Methods, Dispatch, Gaps, Digests })
}

fn Validate_Policy(Authored: &Policy::ProtocolPolicy) -> Result<(), String> {
	for (Name, Value) in [
		("DefaultProvider", Authored.DefaultProvider),
		("DefaultMatch", Authored.DefaultMatch),
		("DefaultState", Authored.DefaultState),
		("TilePrefix", Authored.TilePrefix),
	] {
		if Value.is_empty() {
			return Err(format!("ProtocolPolicy.{Name}: must be non-empty"));
		}
	}

	if !Is_Provider(Authored.DefaultProvider) {
		return Err(format!(
			"ProtocolPolicy.DefaultProvider: invalid provider `{}`",
			Authored.DefaultProvider
		));
	}

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

	for Each in Authored.ProviderOverrides {
		if !Seen.insert(Each.Surface) {
			return Err(format!(
				"ProtocolPolicy.ProviderOverrides: duplicate surface `{}`",
				Each.Surface
			));
		}

		if !Is_Provider(Each.Provider) {
			return Err(format!(
				"ProtocolPolicy.ProviderOverrides.{}: invalid provider `{}`",
				Each.Surface, Each.Provider
			));
		}
	}

	let mut Seen_Excluded: BBTreeSet<&str> = BBTreeSet::new();

	for Shape in Authored.ExcludedShapes {
		if !Seen_Excluded.insert(*Shape) {
			return Err(format!(
				"ProtocolPolicy.ExcludedShapes: duplicate shape `{Shape}`"
			));
		}
	}

	Ok(())
}

fn Is_Provider(Value: &str) -> bool {
	matches!(Value, "Native" | "Relay" | "Discard" | "Passthrough")
}

fn Digest_Lines(Lines: Vec<String>) -> String {
	Hosted::Digest::Bytes::Fn(Lines.join("\n").as_bytes())
}

/// Deterministic SHA-256 hex digest over the handler rows.
pub fn Digest_Handlers(Rows: &[HandlerRow]) -> String {
	Digest_Lines(
		Rows.iter()
			.map(|Row| {
				format!(
					"{}|{}|{}|{}|{}|{}|{}",
					Row.Surface,
					Row.Shape,
					Row.Side,
					Row.Tile,
					Row.Match,
					Row.Provider,
					Row.State
				)
			})
			.collect(),
	)
}

/// Deterministic SHA-256 hex digest over the method rows.
pub fn Digest_Methods(Rows: &[MethodRow]) -> String {
	Digest_Lines(
		Rows.iter()
			.map(|Row| {
				format!(
					"{}|{}|{}|{}",
					Row.Surface, Row.Shape, Row.Method, Row.Side
				)
			})
			.collect(),
	)
}

/// Deterministic SHA-256 hex digest over the dispatch rows.
pub fn Digest_Dispatch(Rows: &[DispatchRow]) -> String {
	Digest_Lines(
		Rows.iter()
			.map(|Row| format!("{}|{}|{}", Row.Surface, Row.Shape, Row.Method))
			.collect(),
	)
}

/// Deterministic SHA-256 hex digest over the gap rows.
pub fn Digest_Gaps(Rows: &[GapRow]) -> String {
	Digest_Lines(
		Rows.iter()
			.map(|Row| format!("{}|{}|{}", Row.Surface, Row.Shape, Row.Reason))
			.collect(),
	)
}

// Canonical CodegenProtocolProtocolRows Container kind (`Body = Struct`).
Carrier::Define_Container_Kind!(
	ProtocolRowsKind,
	"CodegenProtocolProtocolRows",
	ProtocolRows,
	Columns = ["Handlers", "Methods", "Dispatch", "Gaps", "Digests"]
);

/// Canonical Container row for one ProtocolRows.
pub type ProtocolRowsContainer = Carrier::Row<ProtocolRowsKind>;

impl ProtocolRows {
	/// Wraps this ProtocolRows row as one canonical Container row.
	pub fn As_Container(&self) -> ProtocolRowsContainer {
		ProtocolRowsContainer::From_Body(
			String::from("CodegenProtocolProtocolRows"),
			self.clone(),
		)
	}
}

/// Validates one Digests row: Method is required.
pub fn Validate_Digests(Body: &Digests) -> Result<(), String> {
	if Body.Method.trim().is_empty() {
		return Err(String::from("CodegenProtocolDigests: Method is required"));
	}

	Ok(())
}

// Canonical CodegenProtocolDigests Container kind (`Body = Digests`).
Carrier::Define_Container_Kind!(
	DigestsKind,
	"CodegenProtocolDigests",
	Digests,
	Columns = ["Handler", "Method", "Dispatch", "Gap"],
	Validate = Validate_Digests
);

/// Canonical Container row for one Digests.
pub type DigestsContainer = Carrier::Row<DigestsKind>;

impl Digests {
	/// Wraps this Digests row as one canonical Container row.
	pub fn As_Container(&self) -> DigestsContainer {
		DigestsContainer::From_Body(
			format!("CodegenProtocolDigests:{}", self.Method),
			self.clone(),
		)
	}
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	Policy,
	Row::{
		DispatchRow,
		GapRow,
		HandlerRow,
		MethodRow,
		Side_Of,
		Valid_Identifier,
		Valid_Method,
	},
};
