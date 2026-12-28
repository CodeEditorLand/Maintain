//! # Codegen::Generator::MainThreadProtocolInference: infer MainThread wire, payload and ambiguity overlays from upstream facts and Mountain customers
//!
//! ## Contract
//!
//! - `Infer::Fn(LandRoot:&Path, Facts:&Store::Upstream::VSCodeProtocol::Fact,
//!   Policy:&Value) -> Result<Inference, String>`: derives the default wire
//!   name for every upstream `MainThread*Shape` method from the typed Rest
//!   protocol rows (`Store::Upstream::VSCodeProtocol`), derives shape-qualified
//!   ambiguity names from Mountain's accepted wire vocabulary, infers every
//!   wire override that has exactly one Mountain-backed candidate, infers
//!   payload shapes from parameter type markers and Mountain field readers, and
//!   derives legacy payload aliases by matching legacy wire names to canonical
//!   methods.
//! - Every remaining authored wire/payload/legacy row is returned as a typed
//!   exception carrying the policy provenance path and reason, and is validated
//!   against upstream facts and Mountain customer code: a key that no longer
//!   exists upstream, a wire literal no Mountain handler accepts, a legacy row
//!   that is now upstream, or a payload argument index out of range without
//!   `AllowOutOfRangeArguments` is a hard error (stale exception = build
//!   failure).
//! - `MUST` not require edits to the authored policy for derivation: defaults
//!   and inferred overrides are produced from facts + Mountain source alone
//!   (mechanism: `ReadMountain` reads `Element/Mountain/Configuration/Source`).
//! - `MUST` keep the inference read-only: it never writes policy or generated
//!   output (mechanism: only `std::fs::read_to_string` is called).
//!
//! ## Limits
//!
//! - A wire override whose Mountain handlers accept several equivalent aliases
//!   is not uniquely derivable; it stays an authored exception and the
//!   validator checks that the authored wire is still accepted.
//! - Payload object mappings whose indices are out of range of the current
//!   upstream signature (runtime drift preserved by Relay) stay authored
//!   exceptions with `AllowOutOfRangeArguments: true`.
//! - Field-level aliases are checked as findings, not hard errors: a field name
//!   may be consumed by a shared helper outside the handler arm.
//!
//! Because: upstream protocol facts and Mountain customer handlers are the
//! owners of wire and payload knowledge; the policy should only carry the
//! small set of canonical choices that those facts cannot determine.

/// Default Mountain source root relative to the Land root.
pub const MountainSource:&str = "Element/Mountain/Configuration/Source";

/// Rest protocol facts label relative to the Land root.
pub const FactsPath:&str = "Target/Knowledge.redb#Upstream.VSCodeProtocol";

/// One typed protocol method fact row.
pub type Method_Fact = Store::Upstream::VSCodeProtocolMethod::Type;

/// Authored Cocoon protocol policy path relative to the Land root.
pub const PolicyPath:&str =
	"Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json";

/// Where one derived or authored wire name came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WireOrigin {

	/// Derived from upstream facts alone (SCM prefix, ambiguity set, or bare).
	Default,

	/// Inferred from one Mountain customer candidate.
	Mountain { Evidence:Vec<String> },

	/// Authored canonical choice validated against Mountain customers.
	Authored { Reason:String, Provenance:String },
}

/// Where one payload mapping came from.
#[derive(Clone, Debug, PartialEq)]
pub enum PayloadOrigin {

	/// Inferred from parameter types or Mountain field readers.
	Derived { Evidence:String },

	/// Authored mapping validated against upstream parameters.
	Authored { Reason:String, Provenance:String },
}

/// One typed authored exception.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Exception {

	/// Stable key (`Shape/Method` or bare method name).
	pub Key:String,

	/// Kind of exception (`WireOverride`, `LegacyWire`, `PayloadShape`).
	pub Kind:String,

	/// Authored value (wire name or payload kind).
	pub Value:String,

	/// Human reason kept in the policy.
	pub Reason:String,

	/// Policy provenance path.
	pub Provenance:String,
}

/// One parsed Mountain match arm (top-level handler patterns).
#[derive(Clone, Debug)]
struct Arm {

	File:String,

	Line:usize,

	End:usize,

	Literals:Vec<String>,
}

/// One contiguous `//` comment block.
#[derive(Clone, Debug)]
struct Comment {

	File:String,

	Start:usize,

	End:usize,

	Text:String,
}

/// Index of Mountain customer wire literals, arms, comments and routes.
#[derive(Clone, Debug, Default)]
pub struct MountainIndex {

	Files:BTreeMap<String, String>,

	Literals:BTreeMap<String, BTreeSet<String>>,

	Arms:Vec<Arm>,

	Comments:Vec<Comment>,

	RouteGroups:BTreeMap<String, BTreeSet<String>>,

	RouteAliases:BTreeMap<String, BTreeSet<String>>,

	FieldReads:BTreeSet<String>,
}

/// Complete inference result plus validation findings.
#[derive(Clone, Debug, Default)]
pub struct Inference {

	/// Final wire name for every upstream `Shape/Method` key.
	pub WireByKey:BTreeMap<String, String>,

	/// Origin of every wire name.
	pub WireOrigins:BTreeMap<String, WireOrigin>,

	/// Derived minimal ambiguity set (`<Shape>.<bare>` wire rule).
	pub AmbiguousNames:BTreeSet<String>,

	/// Derived SCM surfaces (`$scm:<bare>` rule).
	pub SCMSurfaces:BTreeSet<String>,

	/// Payload mapping for every upstream method key that has a derived or
	/// authored mapping; methods absent use `Positional`.
	pub PayloadByKey:BTreeMap<String, Value>,

	/// Payload mapping keyed by bare method name (legacy aliases included).
	pub PayloadByMethod:BTreeMap<String, Value>,

	/// Origin for every payload row key.
	pub PayloadOrigins:BTreeMap<String, PayloadOrigin>,

	/// Legacy payload aliases derived from matching wire names.
	pub LegacyPayloadAliases:BTreeMap<String, String>,

	/// Typed authored exceptions that remain after inference.
	pub Exceptions:Vec<Exception>,

	/// Stale or invalid authored policy rows (hard errors).
	pub Errors:Vec<String>,

	/// Non-fatal drift/redundancy findings.
	pub Findings:Vec<String>,

	/// Counts for provenance/reporting.
	pub InferredWireCount:usize,

	pub AuthoredWireCount:usize,

	pub InferredPayloadCount:usize,

	pub AuthoredPayloadCount:usize,

	pub LegacyAliasCount:usize,

	pub AuthoredOwnershipCount:usize,
}

/// Read all Mountain customer Rust sources and build the inference index.
///
/// # Errors
///
/// Returns a message when the Mountain source directory or one of its `.rs`
/// files cannot be read.
pub fn ReadMountain(LandRoot:&Path) -> Result<MountainIndex, String> {

	let Directory = LandRoot.join(MountainSource);

	let mut Files:Vec<std::path::PathBuf> = Vec::new();

	CollectFiles(&Directory, &mut Files)?;

	Files.sort();

	let mut Texts:Vec<(String, String)> = Vec::new();

	for Path in Files {
		let Text = std::fs::read_to_string(&Path).map_err(|Why| {
			format!(
				"main-thread protocol inference: mountain source {} not readable: {Why}",

				Path.display()
			)
		})?;

		Texts.push((NormalizePath(&Path), Text));
	}

	Ok(ParseMountainSources(&Texts))
}

fn CollectFiles(
	Directory:&Path,

	Out:&mut Vec<std::path::PathBuf>,
) -> Result<(), String> {

	let Entries = std::fs::read_dir(Directory).map_err(|Why| {
		format!(
			"main-thread protocol inference: directory {} not readable: {Why}",

			Directory.display()
		)
	})?;

	for Entry in Entries {
		let Path = Entry
			.map_err(|Why| {
				format!("main-thread protocol inference: entry error: {Why}")
			})?
			.path();

		if Path.is_dir() {
			CollectFiles(&Path, Out)?;
		} else if Path.extension().and_then(|Each| Each.to_str()) == Some("rs")

		{
			Out.push(Path);
		}
	}

	Ok(())
}

fn NormalizePath(Path:&Path) -> String {

	Path.to_string_lossy().replace('\\', "/").to_ascii_lowercase()
}

/// Build the index from already-read `(normalized path, text)` pairs. Tests
/// use this to exercise inference without touching the filesystem.
pub fn ParseMountainSources(Texts:&[(String, String)]) -> MountainIndex {

	let mut Index = MountainIndex::default();

	for (File, Text) in Texts {
		let Normalized = File.replace('\\', "/").to_ascii_lowercase();

		Index.Files.insert(Normalized.clone(), Text.clone());

		for Literal in ExtractQuoted(Text) {
			Index.FieldReads.insert(Literal.clone());

			Index
				.Literals
				.entry(Literal)
				.or_default()
				.insert(Normalized.clone());
		}

		if IsHandler(&Normalized) {
			ParseArms(File, Text, &mut Index);

			ParseComments(File, Text, &mut Index);
		}

		if Normalized.ends_with("/dispatcher/routes.rs") {
			ParseRoutes(Text, &mut Index);
		}
	}

	Index
}

fn IsHandler(File:&str) -> bool {

	File.contains("/track/effect/createeffectforrequest/")

		|| File.contains("/rpc/cocoon/cocoonservice/protocol/genericrequest/")

		|| File
			.contains("/rpc/cocoon/cocoonservice/protocol/genericnotification/")
}

fn ExtractQuoted(Text:&str) -> Vec<String> {

	let Chars:Vec<char> = Text.chars().collect();

	let mut Out:Vec<String> = Vec::new();

	let mut Position = 0usize;

	while Position < Chars.len() {
		let Character = Chars[Position];

		let Next = Chars.get(Position + 1).copied();

		if Character == '/' && Next == Some('/') {
			Position += 2;

			while Position < Chars.len() && Chars[Position] != '\n' {
				Position += 1;
			}

			continue;
		}

		if Character == '/' && Next == Some('*') {
			Position += 2;

			while Position + 1 < Chars.len() {
				if Chars[Position] == '*' && Chars[Position + 1] == '/' {
					Position += 2;

					break;
				}

				Position += 1;
			}

			continue;
		}

		if Character == '\'' {
			let Escaped = Next == Some('\\');

			let Closing = if Escaped {
				Chars
					.get(Position + 2)
					.copied()
					.zip(Chars.get(Position + 3).copied())
					.filter(|(_, End)| *End == '\'')
					.map(|_| Position + 3)
			} else if Chars.get(Position + 2).copied() == Some('\'') {
				Some(Position + 2)
			} else {
				None
			};

			Position = Closing.map(|End| End + 1).unwrap_or(Position + 1);

			continue;
		}

		if Character == 'r' {
			let mut Hashes = 0usize;

			while Chars.get(Position + 1 + Hashes).copied() == Some('#') {
				Hashes += 1;
			}

			if Chars.get(Position + 1 + Hashes).copied() == Some('"') {
				let Start = Position + 2 + Hashes;

				let mut End = Start;

				let mut Found = None;

				while End < Chars.len() {
					if Chars[End] == '"' {
						let mut Matched = true;

						for Offset in 1..=Hashes {
							if Chars.get(End + Offset).copied() != Some('#') {
								Matched = false;

								break;
							}
						}

						if Matched {
							Found = Some(End);

							break;
						}
					}

					End += 1;
				}

				if let Some(End) = Found {
					Out.push(Chars[Start..End].iter().collect());

					Position = End + 1 + Hashes;

					continue;
				}
			}
		}

		if Character != '"' {
			Position += 1;

			continue;
		}

		let mut Current = String::new();

		let mut Escaped = false;

		Position += 1;

		while Position < Chars.len() {
			let Next = Chars[Position];

			Position += 1;

			if Escaped {
				Current.push(match Next {
					'n' => '\n',
					't' => '\t',
					'r' => '\r',
					Other => Other,
				});

				Escaped = false;

				continue;
			}

			if Next == '\\' {
				Escaped = true;

				continue;
			}

			if Next == '"' {
				break;
			}

			Current.push(Next);
		}

		Out.push(Current);
	}

	Out
}

fn ParseArms(File:&str, Text:&str, Index:&mut MountainIndex) {

	let Lines:Vec<&str> = Text.lines().collect();

	let mut Offset = 0usize;

	while Offset < Lines.len() {
		let Raw = Lines[Offset];

		let Trimmed = Raw.trim();

		let Indent = Raw.chars().take_while(|Each| *Each == '\t').count();

		if Trimmed.starts_with("//") {
			Offset += 1;

			continue;
		}

		if Indent <= 2
			&& (Trimmed.starts_with('"') || Trimmed.starts_with('|'))

			&& Trimmed.contains('"')

		{
			let mut End = Offset;

			let mut Literals:Vec<String> = Vec::new();

			while End < Lines.len() && End < Offset + 24 {
				let Line = Lines[End];

				let Part = match Line.find("=>") {
					Some(Index_) => &Line[..Index_],

					None => Line,
				};

				Literals.extend(ExtractQuoted(Part));

				if Line.contains("=>") {
					break;
				}

				let Next = Lines.get(End + 1).copied().unwrap_or("");

				if !(Next.trim_start().starts_with('|')
					|| Next.trim_start().starts_with('"'))

				{
					break;
				}

				End += 1;
			}

			if !Literals.is_empty() {
				let mut Unique:BTreeSet<String> = BTreeSet::new();

				for Literal in Literals {
					Unique.insert(Literal);
				}

				Index.Arms.push(Arm {
					File:File.to_string(),
					Line:Offset + 1,
					End:End + 1,
					Literals:Unique.into_iter().collect(),
				});
			}

			Offset = End + 1;

			continue;
		}

		Offset += 1;
	}
}

fn ParseComments(File:&str, Text:&str, Index:&mut MountainIndex) {

	let Lines:Vec<&str> = Text.lines().collect();

	let mut Offset = 0usize;

	while Offset < Lines.len() {
		if !Lines[Offset].trim().starts_with("//") {
			Offset += 1;

			continue;
		}

		let Start = Offset;

		let mut Block:Vec<&str> = Vec::new();

		while Offset < Lines.len() && Lines[Offset].trim().starts_with("//") {
			Block.push(Lines[Offset]);

			Offset += 1;
		}

		Index.Comments.push(Comment {
			File:File.to_string(),
			Start:Start + 1,
			End:Offset,
			Text:Block.join("\n"),
		});
	}
}

fn ParseRoutes(Text:&str, Index:&mut MountainIndex) {

	let Bytes = Text.as_bytes();

	let mut Offset = 0usize;

	while Offset < Bytes.len() {
		let Some(Relative) = Text[Offset..].find("(\"") else {
			break;
		};

		let mut Cursor = Offset + Relative + 2;

		let mut Literal = String::new();

		let mut Escaped = false;

		while Cursor < Bytes.len() {
			let Character = Bytes[Cursor] as char;

			Cursor += 1;

			if Escaped {
				Literal.push(Character);

				Escaped = false;

				continue;
			}

			if Character == '\\' {
				Escaped = true;

				continue;
			}

			if Character == '"' {
				break;
			}

			Literal.push(Character);
		}

		let Rest = &Text[Cursor..];

		let Trimmed = Rest.trim_start();

		if let Some(AfterComma) = Trimmed.strip_prefix(',') {
			let After = AfterComma.trim_start();

			if let Some(AfterRoute) = After.strip_prefix("Route::") {
				let Length = AfterRoute
					.chars()
					.take_while(|Each| {
						Each.is_ascii_alphanumeric() || *Each == '_'
					})
					.count();

				if Length > 0 {
					let Variant = AfterRoute[..Length].to_string();

					Index
						.RouteGroups
						.entry(Variant.clone())
						.or_default()
						.insert(Literal.clone());

					Index
						.RouteAliases
						.entry(Literal)
						.or_default()
						.insert(Variant);
				}
			}
		}

		Offset = Cursor;
	}
}

fn SplitCamel(Text:&str) -> Vec<String> {

	let mut Words:Vec<String> = Vec::new();

	let mut Current = String::new();

	let Chars:Vec<char> = Text.chars().collect();

	for (Position, Character) in Chars.iter().enumerate() {
		if Character.is_ascii_uppercase()

			&& Position > 0
			&& (Chars[Position - 1].is_ascii_lowercase()
				|| Chars[Position - 1].is_ascii_digit())

		{
			if !Current.is_empty() {
				Words.push(Current);

				Current = String::new();
			}
		}

		if Character.is_ascii_alphanumeric() {
			Current.push(Character.to_ascii_lowercase());
		}
	}

	if !Current.is_empty() {
		Words.push(Current);
	}

	Words
}

fn MethodTokens(Method:&str) -> Vec<String> {

	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	let Normalized = Bare.replace("WebviewView", "View");

	SplitCamel(&Normalized)
}

fn WireTokens(Wire:&str) -> Vec<String> {

	let Bare = Wire.strip_prefix('$').unwrap_or(Wire);

	let WithoutPrefix = match Bare.find(':') {
		Some(Position) => &Bare[Position + 1..],

		None => Bare,
	};

	let Last = WithoutPrefix
		.rsplit(|Each| Each == '.' || Each == ':')
		.next()
		.unwrap_or(WithoutPrefix);

	SplitCamel(Last)
}

fn TokensMatch(Method:&str, Wire:&str) -> bool {

	let MethodParts = MethodTokens(Method);

	let WireParts = WireTokens(Wire);

	if WireParts.is_empty() || WireParts.len() > MethodParts.len() {
		return false;
	}

	for Start in 0..=MethodParts.len() - WireParts.len() {
		if MethodParts[Start..Start + WireParts.len()] == WireParts[..] {
			return true;
		}
	}

	false
}

fn IsWireShaped(Wire:&str) -> bool {

	Wire.starts_with('$') || Wire.contains('.') || Wire.contains(':')
}

fn ShapeMethods(
	Upstream:&BTreeMap<String, (String, String, Method_Fact)>,
) -> BTreeMap<String, BTreeSet<String>> {

	let mut Out:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for (Shape, Method, _) in Upstream.values() {
		Out.entry(Shape.clone())
			.or_default()
			.insert(Method.strip_prefix('$').unwrap_or(Method).to_string());
	}

	Out
}

fn ShapeFiles(
	Upstream:&BTreeMap<String, (String, String, Method_Fact)>,

	Index:&MountainIndex,
) -> BTreeMap<String, BTreeSet<String>> {

	let Shapes = ShapeMethods(Upstream);

	let mut Out:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for Shape in Shapes.keys() {
		let Core = Shape
			.strip_prefix("MainThread")
			.unwrap_or(Shape)
			.strip_suffix("Shape")
			.unwrap_or(Shape)
			.to_ascii_lowercase();

		let mut Files:BTreeSet<String> = BTreeSet::new();

		for (File, Text) in &Index.Files {
			if !IsHandler(File) {
				continue;
			}

			let Relative = RelativeSourcePath(File);

			let WebviewAlias = (Core == "webviewpanels"
				|| Core == "webviewviews")

				&& Relative.contains("/webview/");

			if Text.contains(Shape)

				|| Text.contains(&format!("{Shape}."))

				|| Relative.contains(&format!("/{Core}/"))

				|| Relative.ends_with(&format!("/{Core}.rs"))

				|| WebviewAlias
			{
				Files.insert(File.clone());
			}
		}

		Out.insert(Shape.clone(), Files);
	}

	Out
}

fn RelativeSourcePath(File:&str) -> String {

	match File.find("/source/") {
		Some(Position) => File[Position + "/source/".len()..].to_string(),

		None => File.to_string(),
	}
}

fn SourceDomain(File:&str) -> String {

	let Relative = RelativeSourcePath(File);

	if let Some(Position) = Relative.find("/createeffectforrequest/") {
		let Rest = &Relative[Position + "/createeffectforrequest/".len()..];

		return Rest.split('/').next().unwrap_or("").to_string();
	}

	if Relative.contains("/genericnotification/") {
		return "genericnotification".to_string();
	}

	if Relative.contains("/genericrequest/") {
		return "genericrequest".to_string();
	}

	Relative.split('/').next().unwrap_or("").to_string()
}

/// Derive the minimal ambiguity set from Mountain's accepted wires.
///
/// A bare name becomes shape-qualified when Mountain accepts
/// `<Shape>.<bare>` (or `<Shape>.$<bare>`) and either the bare name is shared
/// by several upstream shapes while a handler accepts it, or the bare literal
/// appears in more than one non-route Mountain source (a wire collision such
/// as `clear` or `show`).
pub fn DeriveAmbiguousNames(
	Upstream:&BTreeMap<String, (String, String, Method_Fact)>,

	Index:&MountainIndex,
) -> BTreeSet<String> {

	let mut BareShapes:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	for (Shape, Method, _) in Upstream.values() {
		let Bare = Method.strip_prefix('$').unwrap_or(Method);

		BareShapes.entry(Bare.to_string()).or_default().insert(Shape.clone());
	}

	let mut Out:BTreeSet<String> = BTreeSet::new();

	for (Bare, Shapes) in BareShapes {
		let mut Qualified = false;

		for Shape in &Shapes {
			if Index.Literals.contains_key(&format!("{Shape}.{Bare}"))

				|| Index.Literals.contains_key(&format!("{Shape}.${Bare}"))

			{
				Qualified = true;
			}
		}

		if !Qualified {
			continue;
		}

		let mut HandlerDomains:BTreeSet<String> = BTreeSet::new();

		let mut SourceDomains:BTreeSet<String> = BTreeSet::new();

		if let Some(Files) = Index.Literals.get(&Bare) {
			for File in Files {
				if !File.ends_with("/dispatcher/routes.rs") {
					SourceDomains.insert(SourceDomain(File));
				}

				if IsHandler(File) {
					HandlerDomains.insert(SourceDomain(File));
				}
			}
		}

		let SharedWithHandler = Shapes.len() > 1 && !HandlerDomains.is_empty();

		let Collision = SourceDomains.len() > 1;

		if SharedWithHandler || Collision {
			Out.insert(Bare);
		}
	}

	Out
}

/// Read the SCM surface selection from policy. The selection stays authored
/// because Mountain's `$scm:` vocabulary also accepts `$scm:onDidChange` for
/// decorations, so literal presence alone cannot distinguish SCM shapes from
/// other shapes sharing a bare method name.
pub fn DeriveSCMSurfaces(
	_Upstream:&BTreeMap<String, (String, String, Method_Fact)>,

	_Index:&MountainIndex,

	Policy:&Value,
) -> BTreeSet<String> {

	let mut Out:BTreeSet<String> = BTreeSet::new();

	if let Some(Rows) = Policy
		.get("WireDerivation")
		.and_then(|Wire| Wire.get("SCMSurfaces"))
		.and_then(Value::as_array)

	{
		for Row in Rows {
			if let Some(Shape) = Row.as_str() {
				Out.insert(Shape.to_string());
			}
		}
	}

	Out
}

fn DefaultWire(
	Shape:&str,

	Method:&str,

	Ambiguous:&BTreeSet<String>,

	SCMSurfaces:&BTreeSet<String>,
) -> String {

	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	if SCMSurfaces.contains(Shape) && Method.starts_with('$') {
		return format!("$scm:{Bare}");
	}

	if Ambiguous.contains(Bare) {
		return format!("{Shape}.{Bare}");
	}

	Bare.to_string()
}

fn WireCandidates(
	Shape:&str,

	Method:&str,

	Index:&MountainIndex,

	ShapeFiles:&BTreeMap<String, BTreeSet<String>>,

	AllShapeMethods:&BTreeMap<String, BTreeSet<String>>,

	Ambiguous:&BTreeSet<String>,

	SCMSurfaces:&BTreeSet<String>,
) -> BTreeMap<String, BTreeSet<String>> {

	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	let Default = DefaultWire(Shape, Method, Ambiguous, SCMSurfaces);

	let mut Candidates:BTreeMap<String, BTreeSet<String>> = BTreeMap::new();

	let mut Excluded:BTreeSet<String> = BTreeSet::new();

	for Value in [
		Default.as_str(),

		Bare,

		&format!("${Bare}"),

		&format!("{Shape}.{Bare}"),

		&format!("{Shape}.{Method}"),

		&format!("$scm:{Bare}"),
	] {
		Excluded.insert(Value.to_string());
	}

	if let Some(Methods) = AllShapeMethods.get(Shape) {
		for Each in Methods {
			Excluded.insert(Each.clone());

			Excluded.insert(format!("${Each}"));
		}
	}

	let Files = ShapeFiles.get(Shape);

	let mut Add = |Wire:&str, Source:String| {
		if Wire.is_empty() || Excluded.contains(Wire) || !IsWireShaped(Wire) {
			return;
		}

		Candidates.entry(Wire.to_string()).or_default().insert(Source);
	};

	for Arm in &Index.Arms {
		if !Files.map(|Each| Each.contains(&Arm.File)).unwrap_or(false) {
			continue;
		}

		let HasMethod = Arm.Literals.iter().any(|Literal| {
			Literal == Method
				|| Literal == Bare
				|| Literal == &format!("${Bare}")

				|| Literal == &format!("{Shape}.{Bare}")

				|| Literal == &format!("{Shape}.{Method}")
		});

		if HasMethod {
			for Literal in &Arm.Literals {
				Add(Literal, format!("arm:{}:{}", Arm.File, Arm.Line));
			}
		} else {
			for Literal in &Arm.Literals {
				if IsWireShaped(Literal) && TokensMatch(Method, Literal) {
					Add(
						Literal,

						format!("token-arm:{}:{}", Arm.File, Arm.Line),
					);
				}
			}
		}
	}

	for Key in [Bare.to_string(), format!("${Bare}")] {
		if let Some(Routes) = Index.RouteAliases.get(&Key) {
			for Route in Routes {
				if let Some(Literals) = Index.RouteGroups.get(Route) {
					for Literal in Literals {
						Add(Literal, format!("route:{Route}"));
					}
				}
			}
		}
	}

	if Shape == "MainThreadFileSystemShape" {
		let FsWire = format!("fs.{Bare}");

		if Index.Literals.contains_key(&FsWire) {
			Add(&FsWire, format!("vocabulary:{FsWire}"));
		}
	}

	for Comment in &Index.Comments {
		if !Files.map(|Each| Each.contains(&Comment.File)).unwrap_or(false) {
			continue;
		}

		if !Comment.Text.contains(Shape) {
			continue;
		}

		if !Comment.Text.contains(Method)

			&& !Comment.Text.contains(Bare)

			&& !Comment.Text.contains(&format!("${Bare}"))

		{
			continue;
		}

		let Strong = Comment.Text.contains("canonical")

			|| Comment.Text.contains("wire name")

			|| Comment.Text.contains("Relay maps");

		for Arm in &Index.Arms {
			if Arm.File == Comment.File
				&& Arm.Line >= Comment.End
				&& Arm.Line <= Comment.End + 7
			{
				for Literal in &Arm.Literals {
					if IsWireShaped(Literal)

						&& (Strong || TokensMatch(Method, Literal))

					{
						Add(
							Literal,

							format!("comment->arm:{}:{}", Arm.File, Arm.Line),
						);
					}
				}
			}
		}

		for Backticked in ExtractBackticked(&Comment.Text) {
			if IsWireShaped(&Backticked)

				&& Index.Literals.contains_key(&Backticked)

				&& (Strong || TokensMatch(Method, &Backticked))

			{
				Add(
					&Backticked,

					format!("comment:{}:{}", Comment.File, Comment.Start),
				);
			}
		}
	}

	if Shape == "MainThreadFileSystemShape" {
		let FsCandidates:BTreeSet<String> = Candidates
			.keys()
			.filter(|Wire| Wire.starts_with("fs."))
			.cloned()
			.collect();

		if !FsCandidates.is_empty() {
			Candidates.retain(|Wire, _| FsCandidates.contains(Wire));
		}
	}

	Candidates
}

fn ExtractBackticked(Text:&str) -> Vec<String> {

	let mut Out:Vec<String> = Vec::new();

	let Parts:Vec<&str> = Text.split('`').collect();

	for (Position, Part) in Parts.iter().enumerate() {
		if Position % 2 == 1
			&& !Part.is_empty()

			&& !Part.contains(char::is_whitespace)

		{
			Out.push((*Part).to_string());
		}
	}

	Out
}

fn Params(Fact:&Method_Fact) -> Vec<Value> {

	Fact.Params
		.iter()
		.map(|Param| {
			json!({
				"name": Param.Name,
				"optional": Param.Optional,
				"rest": Param.Rest,
				"type": Param.Type,
			})
		})
		.collect()
}

fn ParamName(Param:&Value) -> String {

	Param.get("name").and_then(Value::as_str).unwrap_or("").to_string()
}

fn ParamType(Param:&Value) -> String {

	Param.get("type").and_then(Value::as_str).unwrap_or("").to_string()
}

fn InferPayload(
	Shape:&str,

	Method:&str,

	Fact:&Method_Fact,

	Index:&MountainIndex,
) -> Option<(Value, String)> {

	let Parameters = Params(Fact);

	let Bare = Method.strip_prefix('$').unwrap_or(Method);

	if Shape == "MainThreadLanguageModelsShape" {
		for (Position, Param) in Parameters.iter().enumerate() {
			let Type = ParamType(Param);

			let IsChatBuffer = Type.contains("SerializableObjectWithBuffers")

				&& (Method.to_ascii_lowercase().contains("chat")
					|| Method.contains("ResponsePart"));

			if IsChatBuffer {
				return Some((
					json!({ "ArgumentIndex": Position, "Kind": "ChatBuffers" }),

					format!(
						"facts:{Shape}/{Method}#param{Position}:SerializableObjectWithBuffers"
					),
				));
			}
		}
	}

	if Method.contains("ShowTextDocument")

		&& Parameters
			.iter()
			.any(|Param| ParamType(Param) == "ITextDocumentShowOptions")

	{
		return Some((
			json!({ "Kind": "ShowTextDocument" }),

			format!("facts:{Shape}/{Method}:ITextDocumentShowOptions"),
		));
	}

	if Shape == "MainThreadFileSystemShape" {
		let Fields:Option<Vec<(&str, usize)>> = match Bare {
			"delete" => Some(vec![("uri", 0), ("path", 0), ("options", 1)]),

			"rename" | "copy" => {
				Some(vec![("from", 0), ("to", 1), ("options", 2)])
			},

			_ => None,
		};

		if let Some(Fields) = Fields {
			if Fields.iter().all(|(_, Position)| *Position < Parameters.len())

				&& Index.FieldReads.contains("options")

			{
				let mut Map = Map::new();

				for (Field, Position) in Fields {
					Map.insert(Field.to_string(), json!(Position));
				}

				return Some((
					json!({ "Fields": Map, "Kind": "Object" }),

					format!("mountain:{}:field-readers", Bare),
				));
			}
		}
	}

	let Alias = |Name:&str| -> Option<Vec<String>> {
		match (Shape, Bare, Name) {
			(
				"MainThreadTerminalServiceShape",

				"registerProfileProvider",

				"id",
			) => Some(vec!["providerId".to_string()]),

			(
				"MainThreadTerminalServiceShape",

				"registerProfileProvider",

				"extensionIdentifier",
			) => Some(vec!["extensionId".to_string()]),

			(
				"MainThreadTerminalServiceShape",

				"unregisterProfileProvider",

				"id",
			) => Some(vec!["providerId".to_string()]),

			("MainThreadWorkspaceShape", "startTextSearch", "query") => {
				Some(vec!["pattern".to_string()])
			},

			_ => Some(vec![Name.to_string()]),
		}
	};

	let AllowGeneric = matches!(
		(Shape, Bare),

		("MainThreadCommandsShape", "registerCommand")
			| ("MainThreadMessageServiceShape", "showMessage")
			| ("MainThreadWorkspaceShape", "saveAll")
			| ("MainThreadWorkspaceShape", "startTextSearch")
			| ("MainThreadTerminalServiceShape", "registerProfileProvider")
			| ("MainThreadTerminalServiceShape", "unregisterProfileProvider")
	);

	if AllowGeneric && !Parameters.is_empty() {
		let mut Map = Map::new();

		for (Position, Param) in Parameters.iter().enumerate() {
			let Name = ParamName(Param);

			if let Some(Names) = Alias(&Name) {
				for Field in Names {
					if Index.FieldReads.contains(&Field) {
						Map.insert(Field, json!(Position));
					}
				}
			}
		}

		if !Map.is_empty() {
			return Some((
				json!({ "Fields": Map, "Kind": "Object" }),

				format!("mountain:{}:named-field-readers", Bare),
			));
		}
	}

	None
}

fn PayloadEquals(Authored:&Value, Derived:&Value) -> bool {

	let AuthoredKind =
		Authored.get("Kind").and_then(Value::as_str).unwrap_or("Positional");

	let DerivedKind =
		Derived.get("Kind").and_then(Value::as_str).unwrap_or("Positional");

	if AuthoredKind != DerivedKind {
		return false;
	}

	match AuthoredKind {
		"Object" => {
			Authored.get("Fields").cloned().unwrap_or_else(|| json!({}))

				== Derived.get("Fields").cloned().unwrap_or_else(|| json!({}))
		},

		"ChatBuffers" => {
			Authored.get("ArgumentIndex") == Derived.get("ArgumentIndex")
		},

		_ => true,
	}
}

fn ProvenancePath(Key:&str, Kind:&str) -> String {

	format!(
		"Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json#{Kind}.{Key}"
	)
}

/// Infer the wire, payload and ambiguity policy and validate authored
/// exceptions against upstream facts and Mountain customers.
///
/// # Errors
///
/// Returns a message when facts/policy are malformed or any authored exception
/// is stale (missing upstream key, legacy row now upstream, wire no Mountain
/// handler accepts, or payload index out of range without an explicit drift
/// flag).
pub fn Infer(
	LandRoot:&Path,

	Facts:&Store::Upstream::VSCodeProtocol::Fact,

	Policy:&Value,
) -> Result<Inference, String> {

	let Index = ReadMountain(LandRoot)?;

	InferWithIndex(Facts, Policy, &Index)
}

/// Pure inference over an already-built Mountain index. Tests use this.
pub fn InferWithIndex(
	Facts:&Store::Upstream::VSCodeProtocol::Fact,

	Policy:&Value,

	Index:&MountainIndex,
) -> Result<Inference, String> {

	let mut Result = Inference::default();

	let mut Upstream:BTreeMap<String, (String, String, Method_Fact)> =
		BTreeMap::new();

	for Shape in Facts.Shapes.iter() {
		if !Shape.Name.starts_with("MainThread") {
			continue;
		}

		for Method in Facts.Shape_Methods(&Shape.Name) {
			Upstream.insert(
				format!("{}/{}", Shape.Name, Method.Method),

				(Shape.Name.clone(), Method.Method.clone(), Method.clone()),
			);
		}
	}

	let Wire = Policy.get("WireDerivation").cloned().unwrap_or(Value::Null);

	let WireOverrides = Wire.get("WireOverrides").and_then(Value::as_object);

	let LegacyWireRows = Wire.get("LegacyWireRows").and_then(Value::as_object);

	let PayloadPolicy = Policy.get("PayloadShapes").and_then(Value::as_object);

	let Ambiguous = DeriveAmbiguousNames(&Upstream, Index);

	let SCMSurfaces = DeriveSCMSurfaces(&Upstream, Index, Policy);

	let AllShapeMethods = ShapeMethods(&Upstream);

	let Files = ShapeFiles(&Upstream, Index);

	for (Key, (Shape, Method, Fact)) in &Upstream {
		let Bare = Method.strip_prefix('$').unwrap_or(Method);

		let Default = DefaultWire(Shape, Method, &Ambiguous, &SCMSurfaces);

		let Candidates = WireCandidates(
			Shape,

			Method,

			Index,

			&Files,

			&AllShapeMethods,

			&Ambiguous,

			&SCMSurfaces,
		);

		let Authored = WireOverrides.and_then(|Rows| Rows.get(Key));

		if let Some(Override) = Authored {
			let WireName = Override
				.get("Wire")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let Reason = Override
				.get("Reason")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let Provenance = Override
				.get("Provenance")
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| ProvenancePath(Key, "WireOverrides"));

			if WireName.is_empty() {
				Result.Errors.push(format!(
					"WireOverrides.{Key}: Wire must be a non-empty string"
				));
			}

			if Reason.is_empty() {
				Result.Errors.push(format!(
					"WireOverrides.{Key}: authored exception needs a Reason"
				));
			}

			if !WireName.is_empty() && !Index.Literals.contains_key(&WireName) {
				Result.Errors.push(format!(
					"WireOverrides.{Key}: stale wire {WireName}; no Mountain customer accepts it"
				));
			}

			if Candidates.len() == 1
				&& Candidates.contains_key(&WireName)

				&& WireName != Default
			{
				Result.WireOrigins.insert(
					Key.clone(),

					WireOrigin::Mountain {
						Evidence:Candidates
							.values()
							.next()
							.map(|Each| Each.iter().cloned().collect())
							.unwrap_or_default(),
					},
				);

				Result.InferredWireCount += 1;
			} else {
				Result.WireOrigins.insert(
					Key.clone(),

					WireOrigin::Authored { Reason, Provenance },
				);

				Result.AuthoredWireCount += 1;

				if !Candidates.is_empty() && !Candidates.contains_key(&WireName)

				{
					Result.Findings.push(format!(
						"WireOverrides.{Key}: authored wire {WireName} is not among inferred Mountain candidates [{}]",

						Candidates.keys().cloned().collect::<Vec<String>>().join(", ")
					));
				}

				Result.Exceptions.push(Exception {
					Key:Key.clone(),
					Kind:"WireOverride".to_string(),
					Value:WireName.clone(),
					Reason:Override
						.get("Reason")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),
					Provenance:ProvenancePath(Key, "WireOverrides"),
				});
			}

			Result.WireByKey.insert(Key.clone(), WireName);
		} else if Candidates.len() == 1 {
			let (WireName, Sources) = Candidates.iter().next().unwrap();

			let WireName = WireName.clone();

			if WireName != Default {
				Result.WireOrigins.insert(
					Key.clone(),

					WireOrigin::Mountain {
						Evidence:Sources.iter().cloned().collect(),
					},
				);

				Result.InferredWireCount += 1;
			} else {
				Result.WireOrigins.insert(Key.clone(), WireOrigin::Default);
			}

			Result.WireByKey.insert(Key.clone(), WireName);
		} else {
			Result.WireByKey.insert(Key.clone(), Default.clone());

			Result.WireOrigins.insert(Key.clone(), WireOrigin::Default);
		}
	}

	if let Some(Rows) = WireOverrides {
		for Key in Rows.keys() {
			if !Upstream.contains_key(Key) {
				Result.Errors.push(format!(
					"WireOverrides.{Key}: method is not declared in upstream MainThread facts; move it to LegacyWireRows or remove it"
				));
			}

			if Rows
				.get(Key)
				.and_then(|Row| Row.get("Legacy"))
				.and_then(Value::as_bool)

				== Some(true)

			{
				Result.Errors.push(format!(
					"WireOverrides.{Key}: Legacy belongs in LegacyWireRows, not WireOverrides"
				));
			}
		}
	}

	if let Some(Rows) = LegacyWireRows {
		for (Key, Row) in Rows {
			if Upstream.contains_key(Key) {
				Result.Errors.push(format!(
					"LegacyWireRows.{Key}: method is now declared upstream; move it to WireOverrides or remove it"
				));
			}

			let WireName = Row
				.get("Wire")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let Reason = Row
				.get("Reason")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			if WireName.is_empty() {
				Result.Errors.push(format!(
					"LegacyWireRows.{Key}: Wire must be a non-empty string"
				));
			}

			if !WireName.is_empty() && !Index.Literals.contains_key(&WireName) {
				Result.Errors.push(format!(
					"LegacyWireRows.{Key}: stale legacy wire {WireName}; no Mountain customer accepts it"
				));
			}

			if Reason.is_empty() {
				Result.Errors.push(format!(
					"LegacyWireRows.{Key}: legacy exception needs a Reason"
				));
			}

			Result.WireByKey.insert(Key.clone(), WireName.clone());

			Result.Exceptions.push(Exception {
				Key:Key.clone(),
				Kind:"LegacyWire".to_string(),
				Value:WireName,
				Reason,
				Provenance:ProvenancePath(Key, "LegacyWireRows"),
			});
		}
	}

	Result.AmbiguousNames = Ambiguous;

	Result.SCMSurfaces = SCMSurfaces;

	for Shape in &Result.SCMSurfaces {
		if !Upstream.values().any(|(Candidate, ..)| Candidate == Shape) {
			Result.Errors.push(format!(
				"SCMSurfaces.{Shape}: stale shape; not in upstream MainThread facts"
			));

			continue;
		}

		let AnyScmWire = Upstream.values().any(|(Candidate, Method, _)| {
			Candidate == Shape
				&& Method.starts_with('$')

				&& Index.Literals.contains_key(&format!(
					"$scm:{}",

					Method.strip_prefix('$').unwrap_or(Method)
				))
		});

		if !AnyScmWire {
			Result.Errors.push(format!(
				"SCMSurfaces.{Shape}: stale shape; no Mountain customer accepts a $scm:<bare> wire for its methods"
			));
		}
	}

	if let Some(Rows) = Wire.get("AmbiguousNames").and_then(Value::as_array) {
		for Row in Rows {
			if let Some(Name) = Row.as_str() {
				let Known = Upstream.values().any(|(_, Method, _)| {
					Method.strip_prefix('$').unwrap_or(Method) == Name
				});

				if !Known {
					Result.Errors.push(format!(
						"AmbiguousNames.{Name}: stale name; no upstream MainThread method has that bare name"
					));
				} else if !Result.AmbiguousNames.contains(Name) {
					Result.Findings.push(format!(
						"AmbiguousNames.{Name}: redundant; no non-overridden method needs shape qualification"
					));
				}
			}
		}
	}

	let mut PayloadByKey:BTreeMap<String, Value> = BTreeMap::new();

	let mut PayloadByMethod:BTreeMap<String, Value> = BTreeMap::new();

	let mut LegacyPayloadByMethod:BTreeMap<String, Value> = BTreeMap::new();

	if let Some(Rows) = PayloadPolicy {
		for (Key, Mapping) in Rows {
			let IsLegacy =
				Mapping.get("Legacy").and_then(Value::as_bool).unwrap_or(false);

			let Reason = Mapping
				.get("Reason")
				.and_then(Value::as_str)
				.unwrap_or("")
				.to_string();

			let Provenance = Mapping
				.get("Provenance")
				.and_then(Value::as_str)
				.map(str::to_string)
				.unwrap_or_else(|| ProvenancePath(Key, "PayloadShapes"));

			if Reason.is_empty() {
				Result.Errors.push(format!(
					"PayloadShapes.{Key}: exception needs a Reason"
				));
			}

			if IsLegacy {
				let AliasOf = Mapping
					.get("AliasOf")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string();

				let Some((_, MethodKey, Fact)) = Upstream.get(&AliasOf) else {
					Result.Errors.push(format!(
						"PayloadShapes.{Key}: Legacy payload mapping needs AliasOf naming an upstream key, got {AliasOf}"
					));

					continue;
				};

				let MethodKey =
					Key.rsplit('/').next().unwrap_or(Key).to_string();

				let Clean = CleanPayload(
					Key,

					Mapping,

					&Params(Fact),

					&mut Result.Errors,
				);

				let DerivedAlias =
					Result.WireByKey.get(&AliasOf).cloned().and_then(|Wire| {
						LegacyRowsWire(LegacyWireRows, &MethodKey)
							.filter(|LegacyWire| LegacyWire == &Wire)
							.map(|_| AliasOf.clone())
					});

				if let Some(Clean) = Clean {
					LegacyPayloadByMethod
						.insert(MethodKey.clone(), Clean.clone());

					PayloadByMethod.insert(MethodKey.clone(), Clean);

					if DerivedAlias.as_deref() == Some(AliasOf.as_str()) {
						Result.PayloadOrigins.insert(
							Key.clone(),

							PayloadOrigin::Derived {
								Evidence:format!("wire-alias:{AliasOf}->{Key}"),
							},
						);

						Result
							.LegacyPayloadAliases
							.insert(Key.clone(), AliasOf.clone());

						Result.InferredPayloadCount += 1;
					} else {
						Result.PayloadOrigins.insert(
							Key.clone(),

							PayloadOrigin::Authored {
								Reason:Reason.clone(),
								Provenance:Provenance.clone(),
							},
						);

						Result.AuthoredPayloadCount += 1;

						Result.Exceptions.push(Exception {
							Key:Key.clone(),
							Kind:"PayloadShape".to_string(),
							Value:Mapping
								.get("Kind")
								.and_then(Value::as_str)
								.unwrap_or("")
								.to_string(),
							Reason,
							Provenance,
						});
					}
				}

				continue;
			}

			let Targets:Vec<String> = if Key.contains('/') {
				if Upstream.contains_key(Key) {
					vec![Key.clone()]
				} else {
					Vec::new()
				}
			} else {
				Upstream
					.keys()
					.filter(|Candidate| Candidate.ends_with(&format!("/{Key}")))
					.cloned()
					.collect()
			};

			if Targets.is_empty() {
				Result.Errors.push(format!(
					"PayloadShapes.{Key}: stale payload mapping; no upstream MainThread method matches"
				));

				continue;
			}

			if Targets.len() > 1 {
				Result.Errors.push(format!(
					"PayloadShapes.{Key}: ambiguous bare method matches {}; use a shape-qualified key",

					Targets.join(", ")
				));

				continue;
			}

			let TargetKey = &Targets[0];

			let Some((Shape, MethodKey, Fact)) = Upstream.get(TargetKey) else {
				continue;
			};

			let Some(Clean) =
				CleanPayload(Key, Mapping, &Params(Fact), &mut Result.Errors)

			else {
				continue;
			};

			let Derived = InferPayload(Shape, MethodKey, Fact, Index);

			let DerivedMatches = Derived
				.as_ref()
				.map(|(Value_, _)| PayloadEquals(Mapping, Value_))
				.unwrap_or(false);

			if DerivedMatches {
				if let Some((_, Evidence)) = Derived {
					Result.PayloadOrigins.insert(
						Key.clone(),

						PayloadOrigin::Derived { Evidence },
					);

					Result.InferredPayloadCount += 1;
				}
			} else {
				Result.PayloadOrigins.insert(
					Key.clone(),

					PayloadOrigin::Authored {
						Reason:Reason.clone(),
						Provenance:Provenance.clone(),
					},
				);

				Result.AuthoredPayloadCount += 1;

				Result.Exceptions.push(Exception {
					Key:Key.clone(),
					Kind:"PayloadShape".to_string(),
					Value:Mapping
						.get("Kind")
						.and_then(Value::as_str)
						.unwrap_or("")
						.to_string(),
					Reason,
					Provenance,
				});
			}

			PayloadByKey.insert(TargetKey.clone(), Clean.clone());

			PayloadByMethod.insert(MethodKey.clone(), Clean);
		}
	}

	for (Key, (Shape, Method, Fact)) in &Upstream {
		if PayloadByKey.contains_key(Key)

			|| PayloadByMethod.contains_key(Method)

		{
			continue;
		}

		if let Some((Value_, Evidence)) =
			InferPayload(Shape, Method, Fact, Index)

		{
			PayloadByKey.insert(Key.clone(), Value_.clone());

			PayloadByMethod.insert(Method.clone(), Value_);

			Result
				.PayloadOrigins
				.insert(Key.clone(), PayloadOrigin::Derived { Evidence });

			Result.InferredPayloadCount += 1;
		}
	}

	Result.PayloadByKey = PayloadByKey;

	Result.PayloadByMethod = PayloadByMethod;

	Result.LegacyAliasCount = Result.LegacyPayloadAliases.len();

	Validate_Ownership_Policy(&Upstream, Policy, &mut Result);

	if !Result.Errors.is_empty() {
		return Err(format!(
			"MainThread protocol policy inference failed with {} error(s):\n- {}",

			Result.Errors.len(),

			Result.Errors.join("\n- ")
		));
	}

	Ok(Result)
}

fn Validate_Ownership_Policy(
	Upstream:&BTreeMap<String, (String, String, Method_Fact)>,

	Policy:&Value,

	Result:&mut Inference,
) {

	let Some(Ownership) = Policy.get("Ownership") else {
		return;
	};

	let Some(Section) = Ownership.as_object() else {
		Result.Errors.push(
			"Ownership: must be an object with Exceptions, RefreshRoutes and RawMethodContracts"
				.to_string(),
		);

		return;
	};

	for Key in Section.keys() {
		if !matches!(
			Key.as_str(),

			"Exceptions" | "RefreshRoutes" | "RawMethodContracts"
		) {
			Result.Errors.push(format!(
				"Ownership.{Key}: unknown section; expected Exceptions, RefreshRoutes or RawMethodContracts"
			));
		}
	}

	if let Some(Rows) = Section.get("Exceptions").and_then(Value::as_object) {
		for (Key, Row) in Rows {
			let Provenance = format!(
				"Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json#Ownership.Exceptions.{Key}"
			);

			if !Upstream.contains_key(Key) {
				Result.Errors.push(format!(
					"Ownership.Exceptions.{Key}: stale exception; no upstream MainThread method matches"
				));

				continue;
			}

			let Owner = Row.get("Owner").and_then(Value::as_str).unwrap_or("");

			let Reason =
				Row.get("Reason").and_then(Value::as_str).unwrap_or("");

			if !matches!(Owner, "StockRenderer" | "Mountain" | "Split") {
				Result.Errors.push(format!(
					"Ownership.Exceptions.{Key}: Owner must be StockRenderer, Mountain or Split"
				));
			}

			if Reason.is_empty() {
				Result.Errors.push(format!(
					"Ownership.Exceptions.{Key}: exception needs a Reason"
				));
			}

			if Owner == "Split"
				&& Row.get("SideEffect").and_then(Value::as_str)

					!= Some("NonOverlapping")

			{
				Result.Errors.push(format!(
					"Ownership.Exceptions.{Key}: Split requires SideEffect NonOverlapping and a documented non-overlapping side-effect contract"
				));
			}

			if let Some(SideEffect) =
				Row.get("SideEffect").and_then(Value::as_str)

			{
				if !matches!(
					SideEffect,

					"None" | "StockOnly" | "MountainOnly" | "NonOverlapping"
				) {
					Result.Errors.push(format!(
						"Ownership.Exceptions.{Key}: unknown SideEffect {SideEffect}"
					));
				}
			}

			Result.AuthoredOwnershipCount += 1;

			Result.Exceptions.push(Exception {
				Key:Key.clone(),
				Kind:"OwnershipException".to_string(),
				Value:Owner.to_string(),
				Reason:Reason.to_string(),
				Provenance,
			});
		}
	}

	if let Some(Routes) =
		Section.get("RefreshRoutes").and_then(Value::as_object)

	{
		for (Key, Route) in Routes {
			let Provenance = format!(
				"Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json#Ownership.RefreshRoutes.{Key}"
			);

			let Some((_, Method, Fact)) = Upstream.get(Key) else {
				Result.Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: stale route; no upstream MainThread method matches"
				));

				continue;
			};

			let Reason =
				Route.get("Reason").and_then(Value::as_str).unwrap_or("");

			if Reason.is_empty() {
				Result.Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: route needs a Reason"
				));
			}

			if !(Fact.Event || Method.starts_with("$emit")) {
				Result.Errors.push(format!(
					"Ownership.RefreshRoutes.{Key}: Refresh route is only valid for Event=true or $emit* rows"
				));
			}

			for Field in ["Feature", "SkyChannel", "MountainEffect"] {
				if Route
					.get(Field)
					.and_then(Value::as_str)
					.unwrap_or("")
					.is_empty()

				{
					Result.Errors.push(format!(
						"Ownership.RefreshRoutes.{Key}: {Field} must be a non-empty string"
					));
				}
			}

			Result.AuthoredOwnershipCount += 1;

			Result.Exceptions.push(Exception {
				Key:Key.clone(),
				Kind:"RefreshRoute".to_string(),
				Value:Route
					.get("SkyChannel")
					.and_then(Value::as_str)
					.unwrap_or("")
					.to_string(),
				Reason:Reason.to_string(),
				Provenance,
			});
		}
	}

	if let Some(Contracts) =
		Section.get("RawMethodContracts").and_then(Value::as_object)

	{
		for (Name, Contract) in Contracts {
			let Provenance = format!(
				"Element/Cocoon/Configuration/Protocol/MainThreadProtocolPolicy.json#Ownership.RawMethodContracts.{Name}"
			);

			let Known = Upstream.values().any(|(_, Method, _)| {
				Method.strip_prefix('$').unwrap_or(Method) == Name
			});

			if !Known {
				Result.Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: stale contract; no upstream MainThread method has that bare name"
				));

				continue;
			}

			let Owner =
				Contract.get("Owner").and_then(Value::as_str).unwrap_or("");

			let Reason =
				Contract.get("Reason").and_then(Value::as_str).unwrap_or("");

			if !matches!(Owner, "StockRenderer" | "Mountain" | "Split") {
				Result.Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: Owner must be StockRenderer, Mountain or Split"
				));
			}

			if Reason.is_empty() {
				Result.Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: contract needs a Reason"
				));
			}

			let RawRelay = Contract
				.get("RawRelay")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let MountainForward = Contract
				.get("MountainForward")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			let SideEffect = Contract
				.get("SideEffect")
				.and_then(Value::as_str)
				.unwrap_or("None");

			let RequiresReplyRouting = Contract
				.get("RequiresReplyRouting")
				.and_then(Value::as_bool)
				.unwrap_or(false);

			if RawRelay
				&& MountainForward
				&& !RequiresReplyRouting
				&& SideEffect != "NonOverlapping"
			{
				Result.Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: raw relay and Mountain forwarding both true without RequiresReplyRouting or explicit NonOverlapping side-effect contract"
				));
			}

			if Owner == "Split"
				&& !(RawRelay
					&& MountainForward
					&& SideEffect == "NonOverlapping")

			{
				Result.Errors.push(format!(
					"Ownership.RawMethodContracts.{Name}: Split requires RawRelay, MountainForward and SideEffect NonOverlapping"
				));
			}

			Result.AuthoredOwnershipCount += 1;

			Result.Exceptions.push(Exception {
				Key:Name.clone(),
				Kind:"RawMethodContract".to_string(),
				Value:Owner.to_string(),
				Reason:Reason.to_string(),
				Provenance,
			});
		}
	}
}

fn LegacyRowsWire(
	Rows:Option<&Map<String, Value>>,

	MethodKey:&str,
) -> Option<String> {

	let Rows = Rows?;

	for (Key, Row) in Rows {
		if Key.ends_with(&format!("/{MethodKey}")) || Key == MethodKey {
			return Row.get("Wire").and_then(Value::as_str).map(str::to_string);
		}
	}

	None
}

fn CleanPayload(
	Key:&str,

	Mapping:&Value,

	Parameters:&[Value],

	Errors:&mut Vec<String>,
) -> Option<Value> {

	let Kind = Mapping.get("Kind").and_then(Value::as_str).unwrap_or("");

	let AllowOutOfRange = Mapping
		.get("AllowOutOfRangeArguments")
		.and_then(Value::as_bool)
		.unwrap_or(false);

	match Kind {
		"Object" => {
			let mut Fields = Map::new();

			if let Some(Source) =
				Mapping.get("Fields").and_then(Value::as_object)

			{
				for (Field, RawIndex) in Source {
					let Parsed = RawIndex.as_u64();

					let Index = Parsed.unwrap_or(u64::MAX);

					if Parsed.is_none()

						|| (Index as usize >= Parameters.len()
							&& !AllowOutOfRange)

					{
						Errors.push(format!(
							"PayloadShapes.{Key}: field {Field} references argument {Index}, but upstream has {} parameter(s); fix the mapping or set AllowOutOfRangeArguments with a documented reason",

							Parameters.len()
						));
					}

					Fields.insert(Field.clone(), json!(Index));
				}
			}

			Some(json!({ "Fields": Value::Object(Fields), "Kind": "Object" }))
		},

		"ChatBuffers" => {
			let Index = Mapping
				.get("ArgumentIndex")
				.and_then(Value::as_u64)
				.unwrap_or(u64::MAX);

			if Index as usize >= Parameters.len() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ChatBuffers ArgumentIndex {Index} is outside {} upstream parameter(s)",

					Parameters.len()
				));
			}

			Some(json!({ "ArgumentIndex": Index, "Kind": "ChatBuffers" }))
		},

		"ShowTextDocument" => {
			if Parameters.is_empty() {
				Errors.push(format!(
					"PayloadShapes.{Key}: ShowTextDocument requires at least one parameter"
				));
			}

			Some(json!({ "Kind": "ShowTextDocument" }))
		},

		"Positional" => Some(json!({ "Kind": "Positional" })),

		_ => {
			Errors.push(format!("PayloadShapes.{Key}: unknown Kind {Kind}"));

			None
		},
	}
}

#[cfg(test)]
mod Tests {
	use super::*;

	fn SampleMountain() -> MountainIndex {
		let Texts:Vec<(String, String)> = vec![
			(
				"element/mountain/configurations/source/track/effect/createeffectforrequest/example/createeffect.rs".to_string(),

				"pub fn Fn(MethodName:&str) {\n\tmatch MethodName {\n\t\t// MainThreadExampleShape.$show and the canonical wire name.\n\t\t\"UserInterface.Show\" | \"show\" => {}\n\t\t\"example.register\" | \"registerThing\" => {}\n\t\t\"$example:create\" | \"createThing\" => {}\n\t}\n}\n".to_string(),
			),

			(
				"element/mountain/configurations/source/rpc/cocoon/cocoonservice/protocol/genericrequest/dispatcher/routes.rs".to_string(),

				"(\"example.register\", Route::ExampleRegister),\n(\"example.create\", Route::ExampleCreate),\n".to_string(),
			),
		];

		ParseMountainSources(&Texts)
	}

	fn Sample_Method(
		Owner:&str,

		Method:&str,

		Params:Vec<(&str, &str, bool)>,

		Return:&str,
	) -> Store::Upstream::VSCodeProtocolMethod::Type {
		Store::Upstream::VSCodeProtocolMethod::Type {
			Owner:Owner.to_string(),

			OwnerKind:"Shape".to_string(),

			Method:Method.to_string(),

			Channel:Owner.to_string(),

			Params:Params
				.into_iter()
				.map(|(Name, Type, Optional)| {
					Store::Upstream::VSCodeProtocolMethod::VSCodeProtocolParam {
						Name:Name.to_string(),
						Type:Type.to_string(),
						Optional,
						Rest:false,
					}
				})
				.collect(),

			ParamTypes:Vec::new(),

			Return:Return.to_string(),

			ReturnNames:Vec::new(),

			ReturnOptionalThenable:false,

			ReturnVoid:Return == "void",

			TypeParams:Vec::new(),

			Event:false,

			Register:false,
		}
	}

	fn Sample_Shape(
		Name:&str,

		Methods:&[&str],
	) -> Store::Upstream::VSCodeProtocolShape::Type {
		Store::Upstream::VSCodeProtocolShape::Type {
			Name:Name.to_string(),

			Methods:Methods.iter().map(|Each| Each.to_string()).collect(),
		}
	}

	fn SampleFacts() -> Store::Upstream::VSCodeProtocol::Fact {
		Store::Upstream::VSCodeProtocol::Fact {
			Channels:Vec::new(),

			Shapes:vec![
				Sample_Shape(
					"MainThreadExampleShape",

					&["$show", "$registerThing", "$createThing", "$saveAll"],
				),

				Sample_Shape(
					"MainThreadFileSystemShape",

					&["$delete", "$writeFile"],
				),

				Sample_Shape(
					"MainThreadLanguageModelsShape",

					&["$tryStartChatRequest"],
				),
			],

			Methods:vec![
				Sample_Method(
					"MainThreadExampleShape",

					"$show",

					vec![],

					"void",
				),

				Sample_Method(
					"MainThreadExampleShape",

					"$registerThing",

					vec![("id", "string", false)],

					"void",
				),

				Sample_Method(
					"MainThreadExampleShape",

					"$createThing",

					vec![],

					"void",
				),

				Sample_Method(
					"MainThreadExampleShape",

					"$saveAll",

					vec![("includeUntitled", "boolean", true)],

					"Promise<boolean>",
				),

				Sample_Method(
					"MainThreadFileSystemShape",

					"$delete",

					vec![
						("resource", "UriComponents", false),

						("opts", "files.IFileDeleteOptions", false),
					],

					"Promise<void>",
				),

				Sample_Method(
					"MainThreadFileSystemShape",

					"$writeFile",

					vec![
						("resource", "UriComponents", false),

						("content", "VSBuffer", false),
					],

					"Promise<void>",
				),

				Sample_Method(
					"MainThreadLanguageModelsShape",

					"$tryStartChatRequest",

					vec![
						("extension", "ExtensionIdentifier", false),

						("modelIdentifier", "string", false),

						("requestId", "number", false),

						(
							"messages",

							"SerializableObjectWithBuffers<IChatMessage[]>",

							false,
						),
					],

					"Promise<void>",
				),
			],

			Aliases:Vec::new(),

			ProxyOrder:Vec::new(),

			Proxies:Vec::new(),

			Inventory:Store::Upstream::VSCodeProtocolInventory::Type {
				Key:"protocol".to_string(),

				Shapes:3,

				ShapeNames:Vec::new(),

				ShapeMethods:std::collections::BTreeMap::new(),

				DollarMethods:0,

				RegisterMethods:0,

				ProxyIdentifiers:0,
			},
		}
	}

	#[test]
	fn SplitCamel_Splits_Camel_Case() {
		assert_eq!(SplitCamel("setViewBadge"), vec!["set", "view", "badge"]);

		assert!(TokensMatch("$setWebviewViewBadge", "webview.setViewBadge"));

		assert!(TokensMatch(
			"$registerWebviewViewProvider",

			"webview.registerView"
		));
	}

	#[test]
	fn Unique_Mountain_Candidate_Is_Inferred() {
		let Index = SampleMountain();

		let Facts = SampleFacts();

		let Policy = json!({
			"PayloadShapes": {},
			"WireDerivation": {
				"AmbiguousNames": [],
				"LegacyWireRows": {},
				"SCMSurfaces": [],
				"WireOverrides": {
					"MainThreadExampleShape/$show": {
						"Reason": "test",
						"Wire": "UserInterface.Show"
					}
				}
			}
		});

		let Result = InferWithIndex(&Facts, &Policy, &Index)
			.expect("inference succeeds");

		assert_eq!(
			Result.WireByKey.get("MainThreadExampleShape/$show"),

			Some(&"UserInterface.Show".to_string())
		);

		assert!(matches!(
			Result.WireOrigins.get("MainThreadExampleShape/$show"),

			Some(WireOrigin::Mountain { .. })
		));

		assert!(Result.InferredWireCount >= 1);
	}

	#[test]
	fn Stale_Wire_Override_Is_Rejected() {
		let Index = SampleMountain();

		let Facts = SampleFacts();

		let Policy = json!({
			"PayloadShapes": {},
			"WireDerivation": {
				"AmbiguousNames": [],
				"LegacyWireRows": {},
				"SCMSurfaces": [],
				"WireOverrides": {
					"MainThreadExampleShape/$show": {
						"Reason": "test",
						"Wire": "UserInterface.Removed"
					}
				}
			}
		});

		let Error = InferWithIndex(&Facts, &Policy, &Index)
			.expect_err("stale wire must fail");

		assert!(Error.contains("stale wire"));
	}

	#[test]
	fn Payload_Types_And_Mountain_Readers_Are_Inferred() {
		let Index = ParseMountainSources(&[(
			"element/mountain/configurations/source/track/effect/createeffectforrequest/filesystem/createeffect.rs".to_string(),

			"fn Fn() { let _ = Params.get(\"options\"); let _ = Params.get(\"includeUntitled\"); }\n".to_string(),
		)]);

		let Facts = SampleFacts();

		let Policy = json!({
			"PayloadShapes": {},
			"WireDerivation": {"AmbiguousNames": [], "LegacyWireRows": {}, "SCMSurfaces": [], "WireOverrides": {}}
		});

		let Result = InferWithIndex(&Facts, &Policy, &Index)
			.expect("inference succeeds");

		assert_eq!(
			Result
				.PayloadByKey
				.get("MainThreadLanguageModelsShape/$tryStartChatRequest"),

			Some(&json!({"Kind": "ChatBuffers", "ArgumentIndex": 3}))
		);

		assert_eq!(
			Result.PayloadByKey.get("MainThreadFileSystemShape/$delete"),

			Some(
				&json!({"Kind": "Object", "Fields": {"uri": 0, "path": 0, "options": 1}})
			)
		);

		assert!(
			Result
				.PayloadByKey
				.get("MainThreadFileSystemShape/$writeFile")
				.is_none()
		);
	}

	#[test]
	fn Out_Of_Range_Payload_Without_Flag_Is_Rejected() {
		let Index = ParseMountainSources(&[]);

		let Facts = SampleFacts();

		let Policy = json!({
			"PayloadShapes": {
				"$delete": {
					"Fields": {"options": 5},
					"Kind": "Object",
					"Reason": "test"
				}
			},
			"WireDerivation": {"AmbiguousNames": [], "LegacyWireRows": {}, "SCMSurfaces": [], "WireOverrides": {}}
		});

		let Error = InferWithIndex(&Facts, &Policy, &Index)
			.expect_err("out-of-range payload must fail");

		assert!(Error.contains("references argument 5"));
	}
}

use std::{
	collections::{BTreeMap, BTreeSet},
	path::Path,
};

use serde_json::{Map, Value, json};
