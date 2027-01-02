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
//! - `MUST NOT` keep a second profile or feature list: every flavor compiles
//!   the unified `FeatureCore` core, so `Features` is exactly `FeatureCore`,
//!   then `ReactorBackend` for the Reactor plan, then `RestReactorBuild` for a
//!   Rest-kind Reactor variation, then `DebugREPL` and `DevLog` for a Mountain
//!   debug profile. Every Mountain debug profile is runtime-probed, so a
//!   Mountain debug descriptor without `DebugREPL` fails to compile.
//!   `DebugREPL` is Mountain-only, so a Rest-kind (`Browser`/`Node`) debug
//!   descriptor composes only `DevLog` and claiming `DebugREPL` fails to
//!   compile. It mirrors `Route::Output::Cargo_Features::Compose`.
//! - `Route_Features` is the generated flavor/shell/transport adapter: the
//!   route branches the preset activates at runtime, derived from its
//!   dimensions. It is not the compiled feature list.
//! - `MUST` collect every finding before returning.
//!
//! ## Limits
//!
//! - The predicates validate generated descriptors and caller-supplied facts.
//!   Source-table agreement (`profiles.toml`, pairings, aliases) stays in
//!   `Template::Profiles::Validate` and
//!   `Gate::Check::Surface::Profile_Matrix_Check`.
//! - `RestReactorBuild` is a Rest feature; every other feature in a descriptor
//!   is a Mountain feature.
//! - `Tauri_Consistent` validates the generated shell/variant/pack mapping; the
//!   actual build-branch selection is checked by
//!   `Gate::Check::Surface::Profile_Matrix_Check` through
//!   `Route::Preset::Is_Server_Shell`.

use bbtree::unsync::{BBTreeMap, BBTreeSet};

use super::Descriptor;

/// The five route gates in the canonical order `Route::Output::Features::Fn`
/// emits them.
const ROUTE_GATES: [&str; 5] =
	["RouteServer", "RouteWindow", "RouteEmbedded", "RouteIPC", "RouteCocoon"];

/// Byte-wise text equality usable in `const` evaluation.
const fn Text_Equal(Left: &str, Right: &str) -> bool {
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
const fn Text_Starts_With(Text: &str, Prefix: &str) -> bool {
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
const fn Text_Ends_With(Text: &str, Suffix: &str) -> bool {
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
const fn Name_Is_Base_Plus_Suffix(
	Name: &str,

	Base: &str,

	Suffix: &str,
) -> bool {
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
const fn Has_Feature(Features: &[&str], Name: &str) -> bool {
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
const fn Count_Feature(Features: &[&str], Name: &str) -> usize {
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

/// Whether a descriptor is a Rest-kind (Browser or Node shell) profile. Rest
/// declares no `DebugREPL` feature and compiles no DebugREPL code, so a
/// Rest-kind descriptor never selects `DebugREPL`.
pub const fn Rest_Kind(Descriptor: &Descriptor) -> bool {
	Text_Equal(Descriptor.Shell, "Browser")
		|| Text_Equal(Descriptor.Shell, "Node")
}

/// Whether a descriptor is the Reactor variation of a Rest-kind (Browser or
/// Node shell) profile.
pub const fn Rest_Reactor(Descriptor: &Descriptor) -> bool {
	Descriptor.Reactor && Rest_Kind(Descriptor)
}

/// Whether one route gate must be selected for the given preset dimensions.
///
/// This is the single route-gate policy the descriptor invariants evaluate at
/// compile time; `Route::Output::Features::Fn` composes the same five gates
/// for the generated table. Both derive from the preset dimensions, not from a
/// hand-kept profile list.
pub const fn Route_Gate_Selected(
	Shell: &str,

	Workbench: &str,

	ExtensionHost: &str,

	Transport: &str,

	Gate: &str,
) -> bool {
	Common::Domain::Route::Gate::Selected(
		Shell,
		Workbench,
		ExtensionHost,
		Transport,
		Gate,
	)
}

/// Whether a route gate must be selected for the descriptor's dimensions.
const fn Expected_Route_Gate(Descriptor: &Descriptor, Gate: &str) -> bool {
	Route_Gate_Selected(
		Descriptor.Shell,
		Descriptor.Workbench,
		Descriptor.ExtensionHost,
		Descriptor.Transport,
		Gate,
	)
}

/// `Name`, `Base`, `Reactor`, `Icon` and the Reactor plan umbrella agree.
pub const fn Name_Reactor_Consistent(Descriptor: &Descriptor) -> bool {
	if Descriptor.Reactor != Text_Ends_With(Descriptor.Name, "-reactor") {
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

		// Transitional: the committed table predates the unified core
		// (`ReactorBackend` first). The unified form places `FeatureCore` first
		// and `ReactorBackend` second. Regenerate the descriptors with
		// `Maintain Codegen Profiles` / `Maintain Template`, then drop the
		// legacy arm.
		let Unified = Descriptor.Features.len() >= 2
			&& Text_Equal(Descriptor.Features[0], "FeatureCore")
			&& Text_Equal(Descriptor.Features[1], "ReactorBackend");

		if !Unified
			&& !(!Descriptor.Features.is_empty()
				&& Text_Equal(Descriptor.Features[0], "ReactorBackend"))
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

/// `Route_Features` is exactly the canonical ordered list of route branches
/// the descriptor's Shell/Workbench/ExtensionHost/Transport dimensions activate
/// at runtime (the generated flavor adapter).
pub const fn Route_Gates_Consistent(Descriptor: &Descriptor) -> bool {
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
pub fn Expected_Route_Features(Descriptor: &Descriptor) -> Vec<&'static str> {
	let mut Out: Vec<&'static str> = Vec::new();

	for Gate in ROUTE_GATES {
		if Expected_Route_Gate(Descriptor, Gate) {
			Out.push(Gate);
		}
	}

	Out
}

/// The canonical unified-core composition: `FeatureCore` for every flavor and
/// both plans, then `ReactorBackend` when `Reactor`, then `RestReactorBuild`
/// for a Rest-kind Reactor variation, then `DebugREPL` (Mountain debug
/// profiles only) and `DevLog` when selected. Every Mountain debug profile is
/// runtime-probed, so a Mountain debug descriptor (`DevLog`) that omits
/// `DebugREPL` is rejected at compile time; a Rest-kind debug descriptor that
/// claims Mountain-only `DebugREPL` is rejected too.
const fn Unified_Composition_Consistent(Descriptor: &Descriptor) -> bool {
	let Features = Descriptor.Features;

	let mut Index = 0usize;

	if Index >= Features.len() || !Text_Equal(Features[Index], "FeatureCore") {
		return false;
	}

	Index += 1;

	if Descriptor.Reactor {
		if Index >= Features.len()
			|| !Text_Equal(Features[Index], "ReactorBackend")
		{
			return false;
		}

		Index += 1;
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
		if !Rest_Kind(Descriptor) {
			if Index >= Features.len()
				|| !Text_Equal(Features[Index], "DebugREPL")
			{
				return false;
			}

			Index += 1;
		}

		if Index >= Features.len() || !Text_Equal(Features[Index], "DevLog") {
			return false;
		}

		Index += 1;
	}

	Index == Features.len()
}

/// Transitional legacy composition (pre-unified-core descriptor table):
/// `ReactorBackend` when `Reactor`, then the preset `Route_Features`, then
/// `RestReactorBuild` for a Rest-kind Reactor variation, then `DebugREPL`
/// (Mountain profiles only) and `DevLog`.
/// Accepted only so Maintain can compile with the committed table and
/// regenerate it; drop this arm after regeneration.
const fn Legacy_Composition_Consistent(Descriptor: &Descriptor) -> bool {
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
		if !Rest_Kind(Descriptor) {
			if Index >= Features.len()
				|| !Text_Equal(Features[Index], "DebugREPL")
			{
				return false;
			}

			Index += 1;
		}

		if Index >= Features.len() || !Text_Equal(Features[Index], "DevLog") {
			return false;
		}

		Index += 1;
	}

	Index == Features.len()
}

/// `Features` is the canonical unified-core composition, or the legacy
/// pre-regeneration composition while the committed table is being refreshed.
pub const fn Feature_Composition_Consistent(Descriptor: &Descriptor) -> bool {
	Unified_Composition_Consistent(Descriptor)
		|| Legacy_Composition_Consistent(Descriptor)
}

/// A Rest-kind Reactor variation selects `RestReactorBuild` exactly once; no
/// other profile selects it.
pub const fn Rest_Reactor_Consistent(Descriptor: &Descriptor) -> bool {
	Count_Feature(Descriptor.Features, "RestReactorBuild")
		== (match Rest_Reactor(Descriptor) {
			true => 1usize,

			false => 0usize,
		})
		&& !Has_Feature(Descriptor.Route_Features, "RestReactorBuild")
}

/// Tauri-shell profiles use a Tauri variant/pack and never Electron, Browser or
/// Node markers; non-Tauri profiles never use a Tauri variant.
pub const fn Tauri_Consistent(Descriptor: &Descriptor) -> bool {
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
			|| Text_Equal(Descriptor.Transport, "VinegRPC")
			|| Text_Equal(Descriptor.Transport, "VinegRPCWeb"))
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

/// Legacy Electron-compat shell profiles (Tauri-built Mountain packages; the
/// `Electron` shell and `ElectronIPC` transport are compatibility labels, not
/// a live Electron runtime) map to Desktop/ElectronIPC/ServerNode/Product
/// Desktop/Variant Electron; no other profile uses an Electron-only marker.
pub const fn Electron_Consistent(Descriptor: &Descriptor) -> bool {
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
pub const fn Host_Consistent(Descriptor: &Descriptor) -> bool {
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
			|| Text_Equal(Descriptor.Transport, "VinegRPCWeb")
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

	Descriptor.Boot == (Descriptor.Pack.as_bytes().len() > 0)
}

/// Every intrinsic reason one descriptor is inconsistent; never stops at the
/// first.
pub fn Check(Descriptor: &Descriptor) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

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
			"canonical feature composition failed (unified core): expected FeatureCore + ReactorBackend (reactor only) + RestReactorBuild (Rest-kind reactor only) + DevLog; got {:?} for Route_Features {:?}",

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
pub fn Check_Coverage(Descriptors: &[Descriptor]) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	let mut Seen: BBTreeSet<&str> = BBTreeSet::new();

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
pub fn Check_All(Descriptors: &[Descriptor]) -> Vec<String> {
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
	Descriptor: &Descriptor,

	Mountain: &BBTreeSet<String>,

	Rest: &BBTreeSet<String>,
) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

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
	Descriptors: &[Descriptor],

	Mountain: &BBTreeSet<String>,

	Rest: &BBTreeSet<String>,
) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	for Descriptor in Descriptors {
		for Reason in Check_Declared(Descriptor, Mountain, Rest) {
			Findings.push(format!("profile {}: {Reason}", Descriptor.Name));
		}
	}

	Findings
}

/// The Mountain feature table must agree with the one canonical
/// `FeatureCore::Registry`: `FeatureCore` declares and implies every
/// `FeatureCore` requirement (the five route gates), `ReactorBackend` implies
/// exactly the registry's umbrella members and none of its intentionally
/// opt-in `Reactor_Not_Umbrella` slices, forwards every
/// `Reactor_Umbrella_Forward` build-dependency feature and nothing else, and
/// every declared `Reactor*` slice is classified by the registry.
pub fn Check_Mountain_Features(
	Features: &BBTreeMap<String, Vec<String>>,
) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

	let Core_Requires: &[&str] =
		::FeatureCore::Registry::Feature::Find::Fn("FeatureCore")
			.map(|Row| Row.Requires)
			.unwrap_or(&[]);

	match Features.get("FeatureCore") {
		Some(Core) => {
			if Core_Requires.is_empty() {
				Findings.push(String::from(
					"FeatureCore::Registry: `FeatureCore` declares no required route capabilities",
				));
			}

			for Gate in Core_Requires {
				if !Core.contains(&Gate.to_string()) {
					Findings.push(format!(
						"Mountain Cargo.toml: `FeatureCore` does not imply `{Gate}`; a flavor could compile without a core capability"
					));
				}
			}
		},

		None => {
			Findings.push(String::from(
				"Mountain Cargo.toml: missing `FeatureCore` feature",
			));
		},
	}

	let Umbrella_Members: &[&str] =
		::FeatureCore::Registry::Reactor::Umbrella_Members::Const;

	let Not_Umbrella: &[&str] =
		::FeatureCore::Registry::Reactor::Not_Umbrella::Const;

	match Features.get("ReactorBackend") {
		Some(Umbrella) => {
			for Name in Umbrella_Members {
				if !Umbrella.iter().any(|Each| Each == Name) {
					Findings.push(format!(
						"Mountain Cargo.toml: `ReactorBackend` does not imply `{Name}`; every -reactor profile would compile without it"
					));
				}
			}

			for Name in Not_Umbrella {
				if Umbrella.iter().any(|Each| Each == Name) {
					Findings.push(format!(
						"Mountain Cargo.toml: `ReactorBackend` must not imply `{Name}`; it stays opt-in until its focused tests pass"
					));
				}
			}

			let Forward: &[(&str, &str)] =
				::FeatureCore::Registry::Reactor::Umbrella_Forward::Const;

			for (Dependency, Feature) in Forward {
				let Token = format!("{Dependency}/{Feature}");

				if !Umbrella.iter().any(|Each| Each == &Token) {
					Findings.push(format!(
						"Mountain Cargo.toml: `ReactorBackend` does not forward `{Token}`; -reactor profiles would compile without the build-dependency feature"
					));
				}
			}

			for Token in Umbrella {
				if !Token.contains('/') {
					continue;
				}

				let Forwarded = Forward.iter().any(|(Dependency, Feature)| {
					Token == &format!("{Dependency}/{Feature}")
				});

				if !Forwarded {
					Findings.push(format!(
						"Mountain Cargo.toml: `ReactorBackend` forwards undeclared dependency feature `{Token}`; add it to FeatureCore::Registry::Reactor::Umbrella_Forward::Const"
					));
				}
			}

			for Name in Features.keys() {
				if Name.starts_with("Reactor")
					&& Name != "ReactorBackend"
					&& !Umbrella_Members.contains(&Name.as_str())
					&& !Not_Umbrella.contains(&Name.as_str())
				{
					Findings.push(format!(
						"Mountain Cargo.toml: declared Reactor feature `{Name}` is classified by neither FeatureCore::Registry::Reactor::Umbrella_Members::Const nor FeatureCore::Registry::Reactor::Not_Umbrella::Const"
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

	for Gate in Core_Requires {
		if !Features.contains_key(*Gate) {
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
	/// `Tools::TauriSurface::Validation::Repository::Fn`.
	pub Capability_Errors: Vec<String>,

	/// Plugin-declaration errors from `Validate::Check::Tauri_Config`.
	pub Plugin_Errors: Vec<String>,
}

/// Tauri-hosted profiles require the Tauri capability and plugin facts; other
/// shells do not.
pub fn Check_Host_Facts(
	Descriptor: &Descriptor,

	Facts: &Host_Facts,
) -> Vec<String> {
	let mut Findings: Vec<String> = Vec::new();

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
	Descriptors: &[Descriptor],

	Facts: &Host_Facts,
) -> Vec<String> {
	let Names: Vec<&str> = Descriptors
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

	let mut Findings: Vec<String> = Vec::new();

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
