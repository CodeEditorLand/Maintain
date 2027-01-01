//! # DeriveTransport::Transport::Project::ExtensionAPI: the VSCodeAPI effective classification rows
//!
//! ## Contract
//!
//! - `Rows(LandRoot, Surfaces) -> Result<Vec<Classification>, String>`
//!   classifies one effective provider per `VSCodeAPI/<namespace>/<member>`
//!   member surface:
//!   - `Native`: a manual Mountain tile with a `Resolve` effect serves the
//!     member (`Tile` = the tile `Contract/TILE.rs` id, `Evidence` = the first
//!     tile `Contract/EVIDENCE.rs` row);
//!   - `Relay`: a manual Mountain tile with a `Relay` effect serves the member;
//!   - `Discard` and `Passthrough`: from the typed `Policy::Rows`
//!     classification rows in `ExtensionAPI/Policy.rs`; every row carries one
//!     closed typed reason (`StockExtHost:*` for members the stock extension
//!     host owns in-process, `HostBoundary:OpenExternal` for the one explicit
//!     passthrough member).
//! - No member is defaulted: a `VSCodeAPI` member with neither a tile binding
//!   nor a policy row is refused, so an unknown member fails generation instead
//!   of silently resolving `Passthrough`.
//! - The classified set is the union of the caller `Surfaces` (the derived
//!   `VSCodeAPI/...` names from `VSCodeDTSSurface` and `VSCodeSchema`) and the
//!   surface of every `Store::Upstream::VSCodeAPI` fact row (`namespace.member`
//!   -> `VSCodeAPI/namespace/member`), so every declared API fact maps to one
//!   effective provider row.
//! - Gates: a tile surface outside the classified set, a policy row outside the
//!   set, a policy row that duplicates a tile binding, a tile whose `TILE.rs`
//!   id differs from `Mountain/<Surface>`, a tile with both or neither of a
//!   Relay and a Resolve handler, a duplicate tile surface, a malformed policy
//!   row, an unclassified member and a tile contract count that differs from
//!   the tile registry count in
//!   `Element/Mountain/Configuration/Source/Tile/Registry/Tiles.rs` are all
//!   refused with `Err` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Classification rows only; row emission and publishing stay with
//!   `SurfaceRows::Ensure` and `CodegenTransport` (`Codegen Transport` emits
//!   `Override/<Surface>` rows from these classifications).
//! - No Native handler replay rows are fabricated: the manual tile's
//!   hand-authored `Effect::Resolve` is the host-boundary adapter and no
//!   recorded handler output exists to replay, so a fake `Kind`/`Args`/`Result`
//!   row is never invented.
//! - Reads the Mountain tile contract source files and the Rest `VSCodeAPI`
//!   fact rows at derivation time; it does not dispatch or prove a tile
//!   executes.
//!
//! Because: every VSCodeAPI member cell must be Native, Relay, typed Disabled
//! or an explicit Passthrough with a typed reason, never an unknown or silent
//! default.

#[path = "ExtensionAPI/Policy.rs"]
pub mod Policy;

/// One effective VSCodeAPI member classification row.
pub struct Classification {
	/// Exact `VSCodeAPI/<namespace>/<member>` surface.
	pub Surface: String,

	/// Effective provider (`Native`, `Relay`, `Discard` or `Passthrough`).
	pub Provider: String,

	/// Typed provider or disabled reason.
	pub Reason: String,

	/// Tile id bound to the member (`Mountain/<Surface>`).
	pub Tile: String,

	/// Source evidence: the first tile evidence row or the policy path.
	pub Evidence: String,
}

/// One manual Mountain tile binding derived from the tile contract source.
struct TileBinding {
	Surface: String,

	Provider: String,

	Reason: String,

	Tile: String,

	Evidence: String,
}

/// Classifies one effective provider per VSCodeAPI member surface.
///
/// # Errors
///
/// Returns a message when the policy or a tile contract is malformed, a tile or
/// policy row names a surface outside the derived member set, or a member has
/// no effective provider.
pub fn Rows(
	LandRoot: &Path,

	Surfaces: &[String],
) -> Result<Vec<Classification>, String> {
	Policy::Validate().map_err(|Why| format!("extension-api policy: {Why}"))?;

	let Store_Path =
		LandRoot.join(Common::Profile::Layout::Build::StoreFile::Const);

	let Facts = Store::Upstream::VSCodeAPI::Read(&Store_Path)
		.map_err(|Why| format!("extension-api: VSCodeAPI facts: {Why}"))?;

	let mut Members: BTreeSet<String> = BTreeSet::new();

	for Surface in Surfaces {
		if !Surface.starts_with("VSCodeAPI/") {
			continue;
		}

		Check_Surface(Surface)?;

		Members.insert(Surface.clone());
	}

	for Fact in &Facts {
		if Fact.Key.is_empty() {
			continue;
		}

		let Surface = format!("VSCodeAPI/{}", Fact.Key.replacen('.', "/", 1));

		Check_Surface(&Surface)?;

		Members.insert(Surface);
	}

	let Tiles = Tile_Bindings(LandRoot)?;

	let mut Bound: BTreeMap<String, TileBinding> = BTreeMap::new();

	for Tile in Tiles {
		if !Tile.Surface.starts_with("VSCodeAPI/") {
			continue;
		}

		if !Members.contains(&Tile.Surface) {
			return Err(format!(
				"extension-api: manual tile surface `{}` is not a derived VSCodeAPI member",
				Tile.Surface
			));
		}

		Bound.insert(Tile.Surface.clone(), Tile);
	}

	for Row in Policy::Rows {
		if !Members.contains(Row.Surface) {
			return Err(format!(
				"extension-api policy: `{}` is not a derived VSCodeAPI member (stale classification row)",
				Row.Surface
			));
		}

		if Bound.contains_key(Row.Surface) {
			return Err(format!(
				"extension-api policy: `{}` duplicates a manual tile binding",
				Row.Surface
			));
		}
	}

	let mut Out: Vec<Classification> = Vec::new();

	for Surface in &Members {
		if let Some(Tile) = Bound.get(Surface) {
			Out.push(Classification {
				Surface: Surface.clone(),
				Provider: Tile.Provider.clone(),
				Reason: Tile.Reason.clone(),
				Tile: Tile.Tile.clone(),
				Evidence: Tile.Evidence.clone(),
			});

			continue;
		}

		match Policy::Rows.iter().find(|Row| Row.Surface == Surface.as_str()) {
			Some(Row) => {
				Out.push(Classification {
					Surface: Surface.clone(),
					Provider: Row.Provider.to_string(),
					Reason: Row.Reason.to_string(),
					Tile: format!("Mountain/{Surface}"),
					Evidence: Policy::Path.to_string(),
				})
			},

			None => {
				return Err(format!(
					"extension-api: VSCodeAPI member `{Surface}` has no effective provider; add a typed Policy row or a manual tile binding"
				));
			},
		}
	}

	Ok(Out)
}

/// Checks one classified member surface is `VSCodeAPI/<namespace>/<member>`.
fn Check_Surface(Surface: &str) -> Result<(), String> {
	let Parts: Vec<&str> = Surface.split('/').collect();

	if Parts.len() != 3
		|| Parts[0] != "VSCodeAPI"
		|| Parts[1].is_empty()
		|| Parts[2].is_empty()
	{
		return Err(format!(
			"extension-api: `{Surface}` is not a `VSCodeAPI/<namespace>/<member>` surface"
		));
	}

	Ok(())
}

/// Derives every manual tile binding from the Mountain tile contract source
/// files.
fn Tile_Bindings(LandRoot: &Path) -> Result<Vec<TileBinding>, String> {
	let Mountain_Source =
		LandRoot.join("Element/Mountain/Configuration/Source");

	let mut Files: Vec<PathBuf> = Vec::new();

	for Root in ["VSCodeAPI", "ExtHostRPC"] {
		let Directory = Mountain_Source.join(Root);

		if Directory.is_dir() {
			Collect_Surface_Files(&Directory, &mut Files)?;
		}
	}

	Files.sort();

	if Files.is_empty() {
		return Err(String::from(
			"extension-api: no Mountain tile contract surface files found",
		));
	}

	let mut Out: Vec<TileBinding> = Vec::new();

	for Path in &Files {
		let Contract = Path.parent().ok_or_else(|| {
			format!(
				"extension-api: tile contract `{}` has no directory",
				Path.display()
			)
		})?;

		let Tile_Directory = Contract.parent().ok_or_else(|| {
			format!(
				"extension-api: tile contract `{}` has no tile directory",
				Contract.display()
			)
		})?;

		let Surface = Const_String(Path, "SURFACE")?;

		let Tile = Const_String(&Contract.join("TILE.rs"), "TILE")?;

		let Expected = format!("Mountain/{Surface}");

		if Tile != Expected {
			return Err(format!(
				"extension-api: tile `{Surface}` declares tile id `{Tile}`, expected `{Expected}`"
			));
		}

		let Relay = Tile_Directory.join("Effect/Relay.rs").is_file()
			|| Tile_Directory.join("Relay.rs").is_file();

		let Resolve = Tile_Directory.join("Effect/Resolve.rs").is_file()
			|| Tile_Directory.join("Resolve.rs").is_file();

		let (Provider, Reason) = match (Relay, Resolve) {
			(true, false) => (Policy::ProviderRelay, "ManualTile:Relay"),

			(false, true) => (Policy::ProviderNative, "ManualTile:Resolve"),

			(true, true) => {
				return Err(format!(
					"extension-api: tile `{Surface}` has both a Relay and a Resolve handler"
				));
			},

			(false, false) => {
				return Err(format!(
					"extension-api: tile `{Surface}` has no Effect/Relay.rs or Effect/Resolve.rs handler"
				));
			},
		};

		let Evidence = First_Evidence(&Contract.join("EVIDENCE.rs"), &Surface)?;

		Out.push(TileBinding {
			Surface,
			Provider: Provider.to_string(),
			Reason: Reason.to_string(),
			Tile,
			Evidence,
		});
	}

	Out.sort_by(|Left, Right| Left.Surface.cmp(&Right.Surface));

	for Pair in Out.windows(2) {
		if Pair[0].Surface == Pair[1].Surface {
			return Err(format!(
				"extension-api: duplicate manual tile surface `{}`",
				Pair[0].Surface
			));
		}
	}

	Registry_Count(LandRoot, Out.len())?;

	Ok(Out)
}

/// Gates the scanned manual tile contract count against the tile registry
/// count.
fn Registry_Count(LandRoot: &Path, Tiles: usize) -> Result<(), String> {
	let Path = LandRoot
		.join("Element/Mountain/Configuration/Source/Tile/Registry/Tiles.rs");

	let Text = std::fs::read_to_string(&Path)
		.map_err(|Why| format!("extension-api: tile registry: {Why}"))?;

	let Marker = "pub const Const:[&str;";

	let Start = Text.find(Marker).ok_or_else(|| {
		String::from(
			"extension-api: tile registry has no `pub const Const:[&str; N]` count",
		)
	})?;

	let Rest = &Text[Start + Marker.len()..];

	let End = Rest.find(']').ok_or_else(|| {
		String::from("extension-api: tile registry count is malformed")
	})?;

	let Count: usize = Rest[..End].trim().parse().map_err(|_| {
		String::from("extension-api: tile registry count is not a number")
	})?;

	if Count != Tiles {
		return Err(format!(
			"extension-api: {Tiles} manual tile contracts found but Tile/Registry/Tiles.rs declares {Count}"
		));
	}

	Ok(())
}

/// Reads the tile contract `pub const Const:&str` value.
fn Const_String(Path: &Path, Name: &str) -> Result<String, String> {
	let Text = std::fs::read_to_string(Path)
		.map_err(|Why| format!("extension-api: {}: {Why}", Path.display()))?;

	let Marker = "pub const Const:&str = \"";

	let Start = Text.find(Marker).ok_or_else(|| {
		format!(
			"extension-api: `{}` has no `pub const Const:&str` ({Name})",
			Path.display()
		)
	})?;

	let Rest = &Text[Start + Marker.len()..];

	let End = Rest.find('"').ok_or_else(|| {
		format!(
			"extension-api: `{}` has an unterminated const ({Name})",
			Path.display()
		)
	})?;

	Ok(Rest[..End].to_string())
}

/// Reads the first evidence row of a tile `Contract/EVIDENCE.rs` file.
fn First_Evidence(Path: &Path, Surface: &str) -> Result<String, String> {
	let Text = std::fs::read_to_string(Path).map_err(|Why| {
		format!("extension-api: {Surface} tile evidence: {Why}")
	})?;

	let Start = Text.find("pub const Const:[&str;").ok_or_else(|| {
		format!("extension-api: {Surface} tile evidence has no `pub const Const:[&str; N]` rows")
	})?;

	let Rest = &Text[Start..];

	let Open = Rest.find('"').ok_or_else(|| {
		format!("extension-api: {Surface} tile evidence has no evidence rows")
	})?;

	let After = &Rest[Open + 1..];

	let End = After.find('"').ok_or_else(|| {
		format!("extension-api: {Surface} tile evidence row is unterminated")
	})?;

	Ok(After[..End].to_string())
}

/// Collects every `Contract/SURFACE.rs` file below one source directory.
fn Collect_Surface_Files(
	Directory: &Path,

	Out: &mut Vec<PathBuf>,
) -> Result<(), String> {
	let Entries = std::fs::read_dir(Directory).map_err(|Why| {
		format!("extension-api: {}: {Why}", Directory.display())
	})?;

	for Entry in Entries {
		let Entry = Entry.map_err(|Why| {
			format!("extension-api: {}: {Why}", Directory.display())
		})?;

		let Path = Entry.path();

		if Path.is_dir() {
			Collect_Surface_Files(&Path, Out)?;

			continue;
		}

		if Path.file_name().and_then(|Each| Each.to_str()) != Some("SURFACE.rs")
		{
			continue;
		}

		if Path
			.parent()
			.and_then(|Each| Each.file_name())
			.and_then(|Each| Each.to_str())
			!= Some("Contract")
		{
			continue;
		}

		Out.push(Path);
	}

	Ok(())
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::{Path, PathBuf},
};
