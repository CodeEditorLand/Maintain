//! # Build::Resolution::Profile_Descriptor::Invariants: compile-time and static invariants over the generated profile matrix
//!
//! ## Contract
//!
//! - `Name_Reactor_Consistent`, `Feature_Composition_Consistent`,
//!   `Route_Gates_Consistent`, `Host_Consistent`, `Tauri_Consistent`,
//!   `Electron_Consistent` and `Rest_Reactor_Consistent` are `const fn`
//!   predicates over one generated `Descriptor`. `Profile_Descriptors.rs` emits
//!   `const _: () = assert!(...)` for every profile and predicate, so an
//!   impossible descriptor fails to compile with the profile name in the
//!   diagnostic.
//! - `Check` returns every intrinsic reason for one descriptor; `Check_All`
//!   prefixes each finding with the profile name and adds coverage checks;
//!   `Check_Declared` checks the descriptor's feature list against the
//!   Mountain/Rest `[features]` tables; `Check_Mountain_Features` checks the
//!   `ReactorBackend` umbrella and the five route gates.
//! - `Check_Host_Facts` / `Check_All_Host_Facts` add the Tauri
//!   capability/plugin facts collected by the caller from `Tools::TauriSurface`
//!   / `Validate::Check::Tauri_Config`; this module stays pure and never reads
//!   files.
//! - `MUST NOT` keep a second profile or feature list: the route gate order is
//!   the composer's five gates and feature composition mirrors
//!   `Route::Output::Cargo_Features::Compose`.
//! - `MUST` collect every finding before returning.
//!
//! ## Limits
//!
//! - The predicates validate generated descriptors and caller-supplied facts.
//!   Source-table agreement (`profiles.toml`, pairings, aliases) stays in
//!   `Validate::Check::Profiles`, `Template::Profiles::Validate` and
//!   `Gate::Check::Surface::Profile_Matrix_Check`.
//! - `RestReactorBuild` is a Rest feature; every other feature in a descriptor
//!   is a Mountain feature.
//! - `Tauri_Consistent` validates the generated shell/variant/pack mapping; the
//!   actual build-branch selection is checked by
//!   `Gate::Check::Surface::Profile_Matrix_Check` through
//!   `Route::Preset::Is_Server_Shell`.

use std::collections::{BTreeMap, BTreeSet};

use super::Descriptor;

/// The five route gates in the canonical order `Route::Output::Features::Fn`
/// emits them.
const ROUTE_GATES:[&str; 5] =
	["RouteServer", "RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"];

/// Byte-wise text equality usable in `const` evaluation.
const fn Text_Equal(Left:&str, Right:&str) -> bool {
	let A = Left.as_bytes();

	let B = Right.as_bytes();

	if A.len() != B.len() {
		return false;
	}

	let mut Index = 0usize;

	while Index < A.len() {
		if A[Index] != B[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether `Text` starts with `Prefix`, usable in `const` evaluation.
const fn Text_Starts_With(Text:&str, Prefix:&str) -> bool {
	let A = Text.as_bytes();

	let B = Prefix.as_bytes();

	if A.len() < B.len() {
		return false;
	}

	let mut Index = 0usize;

	while Index < B.len() {
		if A[Index] != B[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether `Text` ends with `Suffix`, usable in `const` evaluation.
const fn Text_Ends_With(Text:&str, Suffix:&str) -> bool {
	let A = Text.as_bytes();

	let B = Suffix.as_bytes();

	if A.len() < B.len() {
		return false;
	}

	let Offset = A.len() - B.len();

	let mut Index = 0usize;

	while Index < B.len() {
		if A[Offset + Index] != B[Index] {
			return false;
		}

		Index += 1;
	}

	true
}

/// Whether `Name` is exactly `Base` followed by `Suffix`.
const fn Name_Is_Base_Plus_Suffix(Name:&str, Base:&str, Suffix:&str) -> bool {
	let N = Name.as_bytes();

	let B = Base.as_bytes();

	let S = Suffix.as_bytes();

	if N.len() != B.len() + S.len() {
		return false;
	}

	let mut Index = 0usize;

	while Index < B.len() {
		if N[Index] != B[Index] {
			return false;
		}

		Index += 1;
	}

	let mut Suffix_Index = 0usize;

	while Suffix_Index < S.len() {
		if N[B.len() + Suffix_Index] != S[Suffix_Index] {
			return false;
		}

		Suffix_Index += 1;
	}

	true
}

/// Whether one feature list contains `Name`, usable in `const` evaluation.
const fn Has_Feature(Features:&[&str], Name:&str) -> bool {
	let mut Index = 0usize;

	while Index < Features.len() {
		if Text_Equal(Features[Index], Name) {
			return true;
		}

		Index += 1;
	}

	false
}

/// How many times one feature list names `Name`, usable in `const`
/// evaluation.
const fn Count_Feature(Features:&[&str], Name:&str) -> usize {
	let mut Count = 0usize;

	let mut Index = 0usize;

	while Index < Features.len() {
		if Text_Equal(Features[Index], Name) {
			Count += 1;
		}

		Index += 1;
	}

	Count
}

/// Whether a descriptor is the Reactor variation of a Rest-kind (Browser or
/// Node shell) profile.
pub const fn Rest_Reactor(Descriptor:&Descriptor) -> bool {
	Descriptor.Reactor
		&& (Text_Equal(Descriptor.Shell, "Browser")
			|| Text_Equal(Descriptor.Shell, "Node"))
}

/// Whether one route gate must be selected for the given preset dimensions.
///
/// This is the single route-gate policy the descriptor invariants evaluate at
/// compile time; `Route::Output::Features::Fn` composes the same five gates
/// for the generated table. Both derive from the preset dimensions, not from a
/// hand-kept profile list.
pub const fn Route_Gate_Selected(
	Shell:&str,

	Workbench:&str,

	ExtensionHost:&str,

	Transport:&str,

	Gate:&str,
) -> bool {
	if Text_Equal(Gate, "RouteServer") {
		Text_Equal(Workbench, "Server")
	} else if Text_Equal(Gate, "RouteWindow") {
		Text_Equal(Shell, "Tauri") && !Text_Equal(Workbench, "None")
	} else if Text_Equal(Gate, "RouteEmbedded") {
		Text_Equal(Workbench, "Embedded")
	} else if Text_Equal(Gate, "RouteIPC") {
		(Text_Equal(Transport, "TauriChannel")
			|| Text_Equal(Transport, "TauriIPC"))
			&& !Text_Equal(Workbench, "Sky")
	} else if Text_Equal(Gate, "RouteCocoon") {
		Text_Equal(ExtensionHost, "CocoonNode")
			|| Text_Equal(ExtensionHost, "CocoonInProcess")
			|| Text_Equal(Transport, "VineGRPC")
			|| Text_Equal(Transport, "VineGRPCWeb")
	} else {
		false
	}
}

/// Whether a route gate must be selected for the descriptor's dimensions.
const fn Expected_Route_Gate(Descriptor:&Descriptor, Gate:&str) -> bool {
	Route_Gate_Selected(
		Descriptor.Shell,
		Descriptor.Workbench,
		Descriptor.ExtensionHost,
		Descriptor.Transport,
		Gate,
	)
}

/// `Name`, `Base`, `Reactor`, `Icon` and the Reactor umbrella agree.
pub const fn Name_Reactor_Consistent(Descriptor:&Descriptor) -> bool {
	let Suffix_Reactor = Text_Ends_With(Descriptor.Name, "-reactor");

	if Descriptor.Reactor != Suffix_Reactor {
		return false;
	}

	if Descriptor.Reactor {
		if !Name_Is_Base_Plus_Suffix(
			Descriptor.Name,
			Descriptor.Base,
			"-reactor",
		) {
			return false;
		}

		if !Text_Equal(Descriptor.Icon, "reactor") {
			return false;
		}

		if Descriptor.Features.is_empty()
			|| !Text_Equal(Descriptor.Features[0], "ReactorBackend")
		{
			return false;
		}
	} else {
		if !Text_Equal(Descriptor.Name, Descriptor.Base) {
			return false;
		}

		if Text_Equal(Descriptor.Icon, "reactor") {
			return false;
		}

		let mut Index = 0usize;

		while Index < Descriptor.Features.len() {
			let Feature = Descriptor.Features[Index];

			if Text_Equal(Feature, "ReactorBackend")
				|| Text_Starts_With(Feature, "Reactor")
				|| Text_Starts_With(Feature, "Proactor")
			{
				return false;
			}

			Index += 1;
		}
	}

	true
}

/// `Route_Features` is exactly the canonical ordered list of gates implied by
/// the descriptor's Shell/Workbench/ExtensionHost/Transport dimensions.
pub const fn Route_Gates_Consistent(Descriptor:&Descriptor) -> bool {
	let mut Actual_Index = 0usize;

	let mut Gate_Index = 0usize;

	while Gate_Index < ROUTE_GATES.len() {
		let Gate = ROUTE_GATES[Gate_Index];

		if Expected_Route_Gate(Descriptor, Gate) {
			if Actual_Index >= Descriptor.Route_Features.len() {
				return false;
			}

			if !Text_Equal(Descriptor.Route_Features[Actual_Index], Gate) {
				return false;
			}

			Actual_Index += 1;
		}

		Gate_Index += 1;
	}

	Actual_Index == Descriptor.Route_Features.len()
}

/// The canonical route gate list implied by a descriptor's dimensions.
pub fn Expected_Route_Features(Descriptor:&Descriptor) -> Vec<&'static str> {
	let mut Out:Vec<&'static str> = Vec::new();

	for Gate in ROUTE_GATES {
		if Expected_Route_Gate(Descriptor, Gate) {
			Out.push(Gate);
		}
	}

	Out
}

/// `Features` is exactly the canonical composition: `ReactorBackend` when
/// `Reactor`, then `Route_Features`, then `RestReactorBuild` for a Rest-kind
/// Reactor variation, then `DevLog` when selected.
pub const fn Feature_Composition_Consistent(Descriptor:&Descriptor) -> bool {
	let Features = Descriptor.Features;

	let mut Index = 0usize;

	if Descriptor.Reactor {
		if Index >= Features.len()
			|| !Text_Equal(Features[Index], "ReactorBackend")
		{
			return false;
		}

		Index += 1;
	}

	let mut Route_Index = 0usize;

	while Route_Index < Descriptor.Route_Features.len() {
		if Index >= Features.len()
			|| !Text_Equal(
				Features[Index],
				Descriptor.Route_Features[Route_Index],
			) {
			return false;
		}

		Index += 1;

		Route_Index += 1;
	}

	if Rest_Reactor(Descriptor) {
		if Index >= Features.len()
			|| !Text_Equal(Features[Index], "RestReactorBuild")
		{
			return false;
		}

		Index += 1;
	}

	if Descriptor.DevLog {
		if Index >= Features.len() || !Text_Equal(Features[Index], "DevLog") {
			return false;
		}

		Index += 1;
	}

	Index == Features.len()
}

/// A Rest-kind Reactor variation selects `RestReactorBuild` exactly once; no
/// other profile selects it.
pub const fn Rest_Reactor_Consistent(Descriptor:&Descriptor) -> bool {
	let Count = Count_Feature(Descriptor.Features, "RestReactorBuild");

	let Expected = match Rest_Reactor(Descriptor) {
		true => 1usize,

		false => 0usize,
	};

	let In_Route_Features =
		Has_Feature(Descriptor.Route_Features, "RestReactorBuild");

	Count == Expected && !In_Route_Features
}

/// Tauri-shell profiles use a Tauri variant/pack and never Electron, Browser or
/// Node markers; non-Tauri profiles never use a Tauri variant.
pub const fn Tauri_Consistent(Descriptor:&Descriptor) -> bool {
	let Is_Tauri = Text_Equal(Descriptor.Shell, "Tauri");

	let Has_Tauri_Variant = Text_Equal(Descriptor.Variant, "Mountain")
		|| Text_Equal(Descriptor.Variant, "Bundled/Workbench");

	if Is_Tauri {
		if !Has_Tauri_Variant {
			return false;
		}

		if Text_Equal(Descriptor.Workbench, "Desktop")
			|| Text_Equal(Descriptor.Transport, "ElectronIPC")
			|| Text_Equal(Descriptor.Product, "Desktop")
		{
			return false;
		}

		if Text_Equal(Descriptor.Pack, "browser")
			|| Text_Equal(Descriptor.Pack, "electron")
		{
			return false;
		}

		if !(Text_Equal(Descriptor.Transport, "TauriIPC")
			|| Text_Equal(Descriptor.Transport, "TauriChannel")
			|| Text_Equal(Descriptor.Transport, "TauriEvents")
			|| Text_Equal(Descriptor.Transport, "ServerWS")
			|| Text_Equal(Descriptor.Transport, "VineGRPC")
			|| Text_Equal(Descriptor.Transport, "VineGRPCWeb"))
		{
			return false;
		}

		if Text_Equal(Descriptor.Transport, "TauriEvents")
			&& !Text_Equal(Descriptor.Workbench, "Sky")
		{
			return false;
		}

		true
	} else {
		!Has_Tauri_Variant
	}
}

/// Electron-shell profiles map to Desktop/ElectronIPC/ServerNode/Product
/// Desktop/Variant Electron; no other profile uses an Electron-only marker.
pub const fn Electron_Consistent(Descriptor:&Descriptor) -> bool {
	let Is_Electron = Text_Equal(Descriptor.Shell, "Electron");

	let Has_Electron_Marker = Text_Equal(Descriptor.Variant, "Electron")
		|| Text_Equal(Descriptor.Workbench, "Desktop")
		|| Text_Equal(Descriptor.Transport, "ElectronIPC")
		|| Text_Equal(Descriptor.Product, "Desktop");

	if Is_Electron {
		Text_Equal(Descriptor.Variant, "Electron")
			&& Text_Equal(Descriptor.Workbench, "Desktop")
			&& Text_Equal(Descriptor.Transport, "ElectronIPC")
			&& Text_Equal(Descriptor.Product, "Desktop")
			&& Text_Equal(Descriptor.ExtensionHost, "ServerNode")
			&& (Text_Equal(Descriptor.Pack, "")
				|| Text_Equal(Descriptor.Pack, "electron"))
	} else {
		!Has_Electron_Marker
	}
}

/// Shell, Workbench, Transport, Variant, Product, Pack and Boot form one valid
/// host mapping across Tauri, Electron, Browser and Node.
pub const fn Host_Consistent(Descriptor:&Descriptor) -> bool {
	let Shell_Tauri = Text_Equal(Descriptor.Shell, "Tauri");

	let Shell_Electron = Text_Equal(Descriptor.Shell, "Electron");

	let Shell_Browser = Text_Equal(Descriptor.Shell, "Browser");

	let Shell_Node = Text_Equal(Descriptor.Shell, "Node");

	if !(Shell_Tauri || Shell_Electron || Shell_Browser || Shell_Node) {
		return false;
	}

	if !Tauri_Consistent(Descriptor) || !Electron_Consistent(Descriptor) {
		return false;
	}

	if Shell_Browser {
		if !(Text_Equal(Descriptor.Variant, "Bundled/Browser")
			|| Text_Equal(Descriptor.Variant, "Browser"))
		{
			return false;
		}

		if !(Text_Equal(Descriptor.Transport, "WebSocketDirect")
			|| Text_Equal(Descriptor.Transport, "ServerWS")
			|| Text_Equal(Descriptor.Transport, "VineGRPCWeb")
			|| Text_Equal(Descriptor.Transport, "None"))
		{
			return false;
		}

		if Text_Equal(Descriptor.Workbench, "Bundled") {
			if !Text_Equal(Descriptor.Pack, "browser") {
				return false;
			}
		} else if Text_Equal(Descriptor.Workbench, "Server") {
			if !Text_Equal(Descriptor.Pack, "") {
				return false;
			}
		} else {
			return false;
		}
	}

	if Shell_Node {
		if !Text_Equal(Descriptor.Variant, "Node") {
			return false;
		}

		if !(Text_Equal(Descriptor.Transport, "WebSocketDirect")
			|| Text_Equal(Descriptor.Transport, "ServerWS")
			|| Text_Equal(Descriptor.Transport, "None"))
		{
			return false;
		}

		if !(Text_Equal(Descriptor.Workbench, "None")
			|| Text_Equal(Descriptor.Workbench, "Server"))
		{
			return false;
		}

		if !Text_Equal(Descriptor.Pack, "") {
			return false;
		}
	}

	if Text_Equal(Descriptor.Workbench, "Desktop") && !Shell_Electron {
		return false;
	}

	if Text_Equal(Descriptor.Workbench, "None") && !Shell_Node {
		return false;
	}

	if Text_Equal(Descriptor.Workbench, "Embedded")
		&& !(Shell_Tauri
			&& Text_Equal(Descriptor.Product, "Static")
			&& Text_Equal(Descriptor.Pack, "workbench")
			&& Descriptor.Boot)
	{
		return false;
	}

	if Text_Equal(Descriptor.Workbench, "Bundled") && !Descriptor.Boot {
		return false;
	}

	if Text_Equal(Descriptor.Product, "Desktop") && !Shell_Electron {
		return false;
	}

	if Text_Equal(Descriptor.Product, "ExtensionHost")
		&& !(Shell_Node && Text_Equal(Descriptor.Workbench, "None"))
	{
		return false;
	}

	if Text_Equal(Descriptor.Product, "IPC")
		&& !(Text_Equal(Descriptor.Workbench, "Bundled")
			&& Text_Equal(Descriptor.Transport, "TauriChannel"))
	{
		return false;
	}

	if Text_Equal(Descriptor.Product, "Server")
		&& !Text_Equal(Descriptor.Workbench, "Server")
	{
		return false;
	}

	if !(Text_Equal(Descriptor.Product, "Static")
		|| Text_Equal(Descriptor.Product, "Server")
		|| Text_Equal(Descriptor.Product, "IPC")
		|| Text_Equal(Descriptor.Product, "Desktop")
		|| Text_Equal(Descriptor.Product, "ExtensionHost"))
	{
		return false;
	}

	let Has_Pack = Descriptor.Pack.as_bytes().len() > 0;

	Descriptor.Boot == Has_Pack
}

/// Every intrinsic reason one descriptor is inconsistent; never stops at the
/// first.
pub fn Check(Descriptor:&Descriptor) -> Vec<String> {
	let mut Findings:Vec<String> = Vec::new();

	if !Name_Reactor_Consistent(Descriptor) {
		Findings.push(format!(
			"name/base/reactor/icon/ReactorBackend invariant failed (Name={}, Base={}, Reactor={}, Icon={}, Features={:?})",
			Descriptor.Name,
			Descriptor.Base,
			Descriptor.Reactor,
			Descriptor.Icon,
			Descriptor.Features
		));
	}

	if !Feature_Composition_Consistent(Descriptor) {
		Findings.push(format!(
			"canonical feature composition failed: expected ReactorBackend (reactor only) + Route_Features + RestReactorBuild (Rest-kind reactor only) + DevLog; got {:?} for Route_Features {:?}",
			Descriptor.Features, Descriptor.Route_Features
		));
	}

	if !Route_Gates_Consistent(Descriptor) {
		let Expected = Expected_Route_Features(Descriptor);

		Findings.push(format!(
			"Route_Features {:?} disagree with Shell={} Workbench={} ExtensionHost={} Transport={}; expected {:?}",
			Descriptor.Route_Features,
			Descriptor.Shell,
			Descriptor.Workbench,
			Descriptor.ExtensionHost,
			Descriptor.Transport,
			Expected
		));
	}

	if !Host_Consistent(Descriptor) {
		Findings.push(format!(
			"host mapping failed: Shell={} Workbench={} Transport={} Variant={} Product={} Pack={:?} Boot={} ExtensionHost={}",
			Descriptor.Shell,
			Descriptor.Workbench,
			Descriptor.Transport,
			Descriptor.Variant,
			Descriptor.Product,
			Descriptor.Pack,
			Descriptor.Boot,
			Descriptor.ExtensionHost
		));
	}

	if !Tauri_Consistent(Descriptor) {
		Findings.push(format!(
			"Tauri-shell mapping failed: Shell={} Variant={} Pack={:?} Workbench={} Transport={} Product={}",
			Descriptor.Shell,
			Descriptor.Variant,
			Descriptor.Pack,
			Descriptor.Workbench,
			Descriptor.Transport,
			Descriptor.Product
		));
	}

	if !Electron_Consistent(Descriptor) {
		Findings.push(format!(
			"Electron-shell mapping failed: Shell={} Variant={} Workbench={} Transport={} Product={} ExtensionHost={} Pack={:?}",
			Descriptor.Shell,
			Descriptor.Variant,
			Descriptor.Workbench,
			Descriptor.Transport,
			Descriptor.Product,
			Descriptor.ExtensionHost,
			Descriptor.Pack
		));
	}

	if !Rest_Reactor_Consistent(Descriptor) {
		Findings.push(format!(
			"Rest-kind Reactor variation invariant failed: Shell={} Reactor={} must select RestReactorBuild exactly once in Features (got {:?}); Route_Features must not carry it",
			Descriptor.Shell, Descriptor.Reactor, Descriptor.Features
		));
	}

	Findings
}

/// Whole-matrix coverage: unique names, a base for every `-reactor`
/// variation and a `-reactor` variation for every base.
pub fn Check_Coverage(Descriptors:&[Descriptor]) -> Vec<String> {
	let mut Findings:Vec<String> = Vec::new();

	let mut Seen:BTreeSet<&str> = BTreeSet::new();

	for Descriptor in Descriptors {
		if Descriptor.Name.is_empty() {
			Findings.push(String::from("profile descriptor has an empty Name"));
		}

		if !Seen.insert(Descriptor.Name) {
			Findings.push(format!(
				"profile {}: duplicate descriptor name",
				Descriptor.Name
			));
		}
	}

	for Descriptor in Descriptors {
		if Descriptor.Reactor {
			if !Seen.contains(Descriptor.Base) {
				Findings.push(format!(
					"profile {}: -reactor variation has no base descriptor `{}`",
					Descriptor.Name, Descriptor.Base
				));
			}
		} else if !Seen
			.contains(format!("{}-reactor", Descriptor.Name).as_str())
		{
			Findings.push(format!(
				"profile {}: base profile has no generated -reactor variation",
				Descriptor.Name
			));
		}
	}

	Findings
}

/// Every intrinsic finding across the matrix, each prefixed with its profile
/// name, plus coverage findings.
pub fn Check_All(Descriptors:&[Descriptor]) -> Vec<String> {
	let mut Findings = Check_Coverage(Descriptors);

	for Descriptor in Descriptors {
		for Reason in Check(Descriptor) {
			Findings.push(format!("profile {}: {Reason}", Descriptor.Name));
		}
	}

	Findings
}

/// Every feature in a descriptor must be declared by its owning crate:
/// `RestReactorBuild` by Rest (only for Rest-kind reactor profiles), every
/// other feature by Mountain.
pub fn Check_Declared(
	Descriptor:&Descriptor,

	Mountain:&BTreeSet<String>,

	Rest:&BTreeSet<String>,
) -> Vec<String> {
	let mut Findings:Vec<String> = Vec::new();

	let Is_Rest_Reactor = Rest_Reactor(Descriptor);

	let Has_Rest_Reactor = Has_Feature(Descriptor.Features, "RestReactorBuild");

	for &Feature in Descriptor.Features {
		if Text_Equal(Feature, "RestReactorBuild") {
			if !Is_Rest_Reactor {
				Findings.push(format!(
					"feature `RestReactorBuild` is selected by a non-Rest profile (Shell={}, Reactor={}); only Browser/Node -reactor profiles may select it",
					Descriptor.Shell, Descriptor.Reactor
				));
			} else if !Rest.contains(Feature) {
				Findings.push(String::from(
					"feature `RestReactorBuild` is not declared in Element/Rest/Cargo.toml; the Rest Reactor build path would fail",
				));
			}

			continue;
		}

		if !Mountain.contains(Feature) {
			Findings.push(format!(
				"feature `{Feature}` is not declared in Element/Mountain/Cargo.toml; the generated alias and pairings would fail to compile"
			));
		}
	}

	if Is_Rest_Reactor && !Has_Rest_Reactor {
		Findings.push(String::from(
			"Rest-kind (Browser/Node) -reactor profile must select `RestReactorBuild`; its ReactorBackend does not compile the Rest Reactor path",
		));
	}

	Findings
}

/// Every declared-feature finding across the matrix, prefixed with the profile
/// name.
pub fn Check_All_Declared(
	Descriptors:&[Descriptor],

	Mountain:&BTreeSet<String>,

	Rest:&BTreeSet<String>,
) -> Vec<String> {
	let mut Findings:Vec<String> = Vec::new();

	for Descriptor in Descriptors {
		for Reason in Check_Declared(Descriptor, Mountain, Rest) {
			Findings.push(format!("profile {}: {Reason}", Descriptor.Name));
		}
	}

	Findings
}

/// The Mountain feature table must declare `ReactorBackend` with every other
/// `Reactor*` gate implied, and all five route gates.
pub fn Check_Mountain_Features(
	Features:&BTreeMap<String, Vec<String>>,
) -> Vec<String> {
	let mut Findings:Vec<String> = Vec::new();

	match Features.get("ReactorBackend") {
		Some(Umbrella) => {
			for Name in Features.keys() {
				if Name.starts_with("Reactor")
					&& Name != "ReactorBackend"
					&& !Umbrella.contains(Name)
				{
					Findings.push(format!(
						"Mountain Cargo.toml: `ReactorBackend` does not imply `{Name}`; every -reactor profile would compile without it"
					));
				}
			}
		},

		None => {
			Findings.push(String::from(
				"Mountain Cargo.toml: missing `ReactorBackend` feature",
			));
		},
	}

	for Gate in ROUTE_GATES {
		if !Features.contains_key(Gate) {
			Findings.push(format!(
				"Mountain Cargo.toml: route gate `{Gate}` is not a declared feature"
			));
		}
	}

	Findings
}

/// Tauri capability/plugin facts collected by the caller from the existing
/// Tauri validators. Empty vectors mean the fact holds.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Host_Facts {
	/// Capability/permission errors from
	/// `Tools::TauriSurface::ValidateRepository`.
	pub Capability_Errors:Vec<String>,

	/// Plugin-declaration errors from `Validate::Check::Tauri_Config`.
	pub Plugin_Errors:Vec<String>,
}

/// Tauri-hosted profiles require the Tauri capability and plugin facts; other
/// shells do not.
pub fn Check_Host_Facts(
	Descriptor:&Descriptor,

	Facts:&Host_Facts,
) -> Vec<String> {
	let mut Findings:Vec<String> = Vec::new();

	if !Text_Equal(Descriptor.Shell, "Tauri") {
		return Findings;
	}

	for Error in &Facts.Capability_Errors {
		Findings.push(format!(
			"Tauri-hosted profile requires the Tauri capability surface: {Error}"
		));
	}

	for Error in &Facts.Plugin_Errors {
		Findings.push(format!(
			"Tauri-hosted profile requires declared Tauri plugins: {Error}"
		));
	}

	Findings
}

/// Every Tauri capability/plugin fact failure across the Tauri-shell profiles,
/// naming every affected profile and the underlying existing-validator error.
pub fn Check_All_Host_Facts(
	Descriptors:&[Descriptor],

	Facts:&Host_Facts,
) -> Vec<String> {
	let Names:Vec<&str> = Descriptors
		.iter()
		.filter(|Each| Each.Shell == "Tauri")
		.map(|Each| Each.Name)
		.collect();

	if Names.is_empty()
		|| (Facts.Capability_Errors.is_empty()
			&& Facts.Plugin_Errors.is_empty())
	{
		return Vec::new();
	}

	let Joined = Names.join(", ");

	let mut Findings:Vec<String> = Vec::new();

	for Error in &Facts.Capability_Errors {
		Findings.push(format!(
			"Tauri-hosted profiles ({Joined}) capability requirement: {Error}"
		));
	}

	for Error in &Facts.Plugin_Errors {
		Findings.push(format!(
			"Tauri-hosted profiles ({Joined}) plugin requirement: {Error}"
		));
	}

	Findings
}
