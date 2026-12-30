//! # Codegen::Generator::Surface::Rows: derive the surface rows and digests from upstream facts and policy
//!
//! ## Contract
//!
//! - `Struct`: the derived generated rows, override rows, Native handler rows
//!   and their three digests.
//! - `Derive(<Protocol>, <Dts>, <Schema>, <Policy>) -> Result<Struct, String>`:
//!   takes the declared surface set as `ExtHostRPC/<Shape>` from the protocol
//!   inventory shape names union proxy order, `VSCodeAPI/<Namespace>/<Name>`
//!   from the d.ts surface pairs union the language-feature `languages` methods
//!   and API functions, and `Node/<builtin>` from the policy builtins; emits
//!   one generated row per declared surface (`Tile = <TilePrefix>/<Surface>`,
//!   `Provider = Native` when a policy shortcut names it else
//!   `DefaultProvider`, `Match = DefaultMatch`, `State = DefaultState`), one
//!   override row per authored override (inheriting empty fields from the
//!   generated row or the policy defaults) and one Native handler row per
//!   shortcut entry, sorted by `Surface` then `Args`.
//! - `Digest_*`: deterministic SHA-256 hex digest over each table's `|`-joined
//!   cells in row order (`Surface|Tile|Match|Provider|State` for the generated
//!   and override tables, `Surface|Kind|Args|Result` for Native).
//! - Refuses an empty declared surface set, a malformed surface segment, an
//!   invalid policy default, a duplicate shortcut or override surface, a
//!   duplicate `(Surface, Args)` Native handler, an invalid override provider
//!   or state, and a shortcut or override surface that is not declared as
//!   `Err(String)`.
//!
//! ## Limits
//!
//! - Rows come only from the typed upstream facts and the typed policy; no
//!   probe ledger or generated module is read.
//! - Override rows never rewrite the generated table; runtime lookup prefers
//!   the override table under `Surface_Override`.

/// The derived surface row set and its digests.
pub struct Struct {
	/// The declared generated rows, sorted by `Surface`.
	pub Generated:Vec<SurfaceRow>,

	/// The authored override rows, sorted by `Surface`.
	pub Overrides:Vec<SurfaceRow>,

	/// The recorded Native handler rows, sorted by `Surface` then `Args`.
	pub Native:Vec<NativeRow>,

	/// The three table digests.
	pub Digests:Digests,
}

/// The three deterministic table digests.
pub struct Digests {
	/// Digest over the generated rows.
	pub Generated:String,

	/// Digest over the override rows.
	pub Override:String,

	/// Digest over the Native handler rows.
	pub Native:String,
}

/// Derive the surface rows and digests from the upstream facts and the typed
/// policy.
///
/// # Errors
///
/// Returns a message when the policy is invalid, the declared surface set is
/// empty or a surface segment is malformed.
pub fn Derive(
	Protocol:&Store::Upstream::VSCodeProtocol::Fact,

	Dts:&[Store::Upstream::VSCodeDTSSurface::Type],

	Schema:&Store::Upstream::VSCodeSchema::Fact,

	Authored:&Policy::Type,
) -> Result<Struct, String> {
	Validate_Policy(Authored)?;

	let mut Declared:BBTreeSet<String> = BBTreeSet::new();

	for Name in &Protocol.Inventory.ShapeNames {
		if !Valid_Segment(Name) {
			return Err(format!(
				"surface: upstream protocol shape `{Name}` is not a valid surface segment"
			));
		}

		Declared.insert(format!("ExtHostRPC/{Name}"));
	}

	for Each in &Protocol.ProxyOrder {
		if !Valid_Segment(&Each.Name) {
			return Err(format!(
				"surface: upstream proxy shape `{}` is not a valid surface segment",
				Each.Name
			));
		}

		Declared.insert(format!("ExtHostRPC/{}", Each.Name));
	}

	for Each in Dts {
		if !Valid_Segment(&Each.Namespace) || !Valid_Segment(&Each.Name) {
			return Err(format!(
				"surface: upstream d.ts surface `{}/{}` is not a valid surface segment",
				Each.Namespace, Each.Name
			));
		}

		Declared.insert(format!("VSCodeAPI/{}/{}", Each.Namespace, Each.Name));
	}

	for Each in &Schema.Methods {
		if Each.Owner != "languages" {
			continue;
		}

		if !Valid_Segment(&Each.Name) {
			return Err(format!(
				"surface: upstream schema method `{}` is not a valid surface segment",
				Each.Name
			));
		}

		Declared.insert(format!("VSCodeAPI/{}/{}", Each.Owner, Each.Name));
	}

	for Each in &Schema.API {
		if Each.Namespace.is_empty() || Each.Name.is_empty() {
			continue;
		}

		if !Valid_Segment(&Each.Namespace) || !Valid_Segment(&Each.Name) {
			return Err(format!(
				"surface: upstream API function `{}/{}` is not a valid surface segment",
				Each.Namespace, Each.Name
			));
		}

		Declared.insert(format!("VSCodeAPI/{}/{}", Each.Namespace, Each.Name));
	}

	for Builtin in Authored.NodeBuiltins {
		if !Valid_Segment(Builtin) {
			return Err(format!(
				"surface: policy node builtin `{Builtin}` is not a valid surface segment"
			));
		}

		Declared.insert(format!("Node/{Builtin}"));
	}

	if Declared.is_empty() {
		return Err(String::from(
			"surface: the upstream facts declare no surfaces",
		));
	}

	let mut Shortcuts:BBTreeMap<&str, &Policy::ShortcutRow> = BBTreeMap::new();

	for Each in Authored.Shortcuts {
		if !Declared.contains(Each.Surface) {
			return Err(format!(
				"SurfacePolicy.Shortcuts: surface `{}` is not a declared surface",
				Each.Surface
			));
		}

		Shortcuts.insert(Each.Surface, Each);
	}

	let mut Generated:Vec<SurfaceRow> = Vec::with_capacity(Declared.len());

	for Surface in &Declared {
		let Provider = match Shortcuts.contains_key(Surface.as_str()) {
			true => "Native",

			false => Authored.DefaultProvider,
		};

		Generated.push(SurfaceRow {
			Surface:Surface.clone(),

			Tile:format!("{}/{}", Authored.TilePrefix, Surface),

			Match:Authored.DefaultMatch.to_string(),

			Provider:Provider.to_string(),

			State:Authored.DefaultState.to_string(),
		});
	}

	let mut Native:Vec<NativeRow> = Vec::new();

	let mut Native_Seen:BBTreeSet<(String, String)> = BBTreeSet::new();

	for Shortcut in Authored.Shortcuts {
		for Entry in Shortcut.Entries {
			if !Native_Seen
				.insert((Shortcut.Surface.to_string(), Entry.Args.to_string()))
			{
				return Err(format!(
					"SurfacePolicy.Shortcuts: duplicate Native handler for `{}` args `{}`",
					Shortcut.Surface, Entry.Args
				));
			}

			Native.push(NativeRow {
				Surface:Shortcut.Surface.to_string(),

				Kind:Shortcut.Kind.to_string(),

				Args:Entry.Args.to_string(),

				Result:Entry.Result.to_string(),
			});
		}
	}

	Native.sort_by(|Left, Right| {
		Left.Surface
			.cmp(&Right.Surface)
			.then_with(|| Left.Args.cmp(&Right.Args))
	});

	let Base:BBTreeMap<&str, &SurfaceRow> =
		Generated.iter().map(|Row| (Row.Surface.as_str(), Row)).collect();

	let mut Override_Map:BBTreeMap<String, SurfaceRow> = BBTreeMap::new();

	for Each in Authored.Overrides {
		if !Declared.contains(Each.Surface) {
			return Err(format!(
				"SurfacePolicy.Overrides: surface `{}` is not a declared surface",
				Each.Surface
			));
		}

		if Override_Map.contains_key(Each.Surface) {
			return Err(format!(
				"SurfacePolicy.Overrides: duplicate surface `{}`",
				Each.Surface
			));
		}

		let Inherit = Base.get(Each.Surface).copied();

		let Tile = match Each.Tile.is_empty() {
			true => {
				Inherit.map(|Row| Row.Tile.clone()).unwrap_or_else(|| {
					format!("{}/{}", Authored.TilePrefix, Each.Surface)
				})
			},

			false => Each.Tile.to_string(),
		};

		let Match = match Each.Match.is_empty() {
			true => {
				Inherit
					.map(|Row| Row.Match.clone())
					.unwrap_or_else(|| Authored.DefaultMatch.to_string())
			},

			false => Each.Match.to_string(),
		};

		let Provider = match Each.Provider.is_empty() {
			true => {
				Inherit
					.map(|Row| Row.Provider.clone())
					.unwrap_or_else(|| Authored.DefaultProvider.to_string())
			},

			false => Each.Provider.to_string(),
		};

		if !Is_Provider(&Provider) {
			return Err(format!(
				"SurfacePolicy.Overrides.{}: invalid provider `{Provider}`",
				Each.Surface
			));
		}

		let State = match Each.State.is_empty() {
			true => Authored.OverrideState.to_string(),

			false => Each.State.to_string(),
		};

		if State != Authored.OverrideState {
			return Err(format!(
				"SurfacePolicy.Overrides.{}: state `{State}` must be `{}`",
				Each.Surface, Authored.OverrideState
			));
		}

		Override_Map.insert(
			Each.Surface.to_string(),
			SurfaceRow {
				Surface:Each.Surface.to_string(),

				Tile,

				Match,

				Provider,

				State,
			},
		);
	}

	drop(Base);

	let Overrides:Vec<SurfaceRow> = Override_Map.into_values().collect();

	let Digests = Digests {
		Generated:Digest_Surfaces(&Generated),

		Override:Digest_Surfaces(&Overrides),

		Native:Digest_Native(&Native),
	};

	Ok(Struct { Generated, Overrides, Native, Digests })
}

fn Validate_Policy(Authored:&Policy::Type) -> Result<(), String> {
	for (Name, Value) in [
		("DefaultProvider", Authored.DefaultProvider),
		("DefaultMatch", Authored.DefaultMatch),
		("DefaultState", Authored.DefaultState),
		("OverrideState", Authored.OverrideState),
		("TilePrefix", Authored.TilePrefix),
	] {
		if Value.is_empty() {
			return Err(format!("SurfacePolicy.{Name}: must be non-empty"));
		}
	}

	if !Is_Provider(Authored.DefaultProvider) {
		return Err(format!(
			"SurfacePolicy.DefaultProvider: invalid provider `{}`",
			Authored.DefaultProvider
		));
	}

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	for Each in Authored.Shortcuts {
		if Each.Surface.is_empty()
			|| Each.Kind.is_empty()
			|| Each.Entries.is_empty()
		{
			return Err(format!(
				"SurfacePolicy.Shortcuts: surface `{}` needs a kind and entries",
				Each.Surface
			));
		}

		if !Seen.insert(Each.Surface) {
			return Err(format!(
				"SurfacePolicy.Shortcuts: duplicate surface `{}`",
				Each.Surface
			));
		}
	}

	let mut Seen_Override:BBTreeSet<&str> = BBTreeSet::new();

	for Each in Authored.Overrides {
		if Each.Surface.is_empty() {
			return Err(String::from(
				"SurfacePolicy.Overrides: a row needs a surface",
			));
		}

		if !Seen_Override.insert(Each.Surface) {
			return Err(format!(
				"SurfacePolicy.Overrides: duplicate surface `{}`",
				Each.Surface
			));
		}

		if !Each.Provider.is_empty() && !Is_Provider(Each.Provider) {
			return Err(format!(
				"SurfacePolicy.Overrides.{}: invalid provider `{}`",
				Each.Surface, Each.Provider
			));
		}

		if !Each.State.is_empty() && Each.State != Authored.OverrideState {
			return Err(format!(
				"SurfacePolicy.Overrides.{}: invalid state `{}`",
				Each.Surface, Each.State
			));
		}
	}

	Ok(())
}

fn Is_Provider(Value:&str) -> bool {
	matches!(Value, "Native" | "Relay" | "Discard" | "Passthrough")
}

fn Digest_Lines(Lines:Vec<String>) -> String {
	Hosted::Digest::Bytes::Fn(Lines.join("\n").as_bytes())
}

/// Deterministic SHA-256 hex digest over one surface row table.
pub fn Digest_Surfaces(Rows:&[SurfaceRow]) -> String {
	Digest_Lines(
		Rows.iter()
			.map(|Row| {
				format!(
					"{}|{}|{}|{}|{}",
					Row.Surface, Row.Tile, Row.Match, Row.Provider, Row.State
				)
			})
			.collect(),
	)
}

/// Deterministic SHA-256 hex digest over the Native handler rows.
pub fn Digest_Native(Rows:&[NativeRow]) -> String {
	Digest_Lines(
		Rows.iter()
			.map(|Row| {
				format!(
					"{}|{}|{}|{}",
					Row.Surface, Row.Kind, Row.Args, Row.Result
				)
			})
			.collect(),
	)
}

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::{
	Policy,
	Row::{NativeRow, SurfaceRow, Valid_Segment},
};
