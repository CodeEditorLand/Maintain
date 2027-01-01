//! # CodegenSync::Sync::Registry::SkyChannel::Render: render the Sky channel mirror as TypeScript
//!
//! ## Contract
//!
//! - `Fn(Found:&[Channel::Struct]) -> Type<String>`: render the
//!   `SkyChannels.ts` template by filling its named slots through
//!   `Render::Template::Fill` with a shared segment pool over the `EmittedFrom`
//!   emitter paths, one path table of segment indices, the channel name tuple
//!   and positional rows (`[NameIndex, EmittedFromPathIndices,
//!   ListenedFromSky, DomMirrorIndex]`) decoded at load. The exported
//!   `SkyChannelName` union, `SkyChannels` rows (names, emitter paths,
//!   listener flag, DomMirror DOM event name, order) and `SkyChannelCount`
//!   are emitted from the same rows; the repeated path prefixes and per-row
//!   field names are no longer emitted.
//! - `MUST` run only on a pre-render miss: `Sync::Run::Fn` scans the rows
//!   through `Rows::Fn`, probes `Emit::Skip::Begin` on the canonical row digest
//!   plus the authored template source digest with renderer identity/version
//!   `CodegenSync::Sync::Registry::SkyChannel::Render/1` and the Sync producer, and
//!   calls this fill only on a miss; a hit skips it and reports unchanged.
//! - The shared write stage gates the emitted `.ts` once at its real path; this
//!   renderer does not type-check the template output.
//! - `MUST NOT` write; the caller owns the pre-render, dry-run and write
//!   decision.

/// Render the Sky channel mirror as TypeScript.
pub fn Fn(Found:&[Channel::ProjectChannelRow]) -> ErrorResultType<String> {

	let mut Segments:Vec<String> = Vec::new();

	let mut Segment_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Paths:Vec<String> = Vec::new();

	let mut Path_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Names:Vec<String> = Vec::new();

	let mut Name_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut DomMirrors:Vec<String> = Vec::new();

	let mut DomMirror_Index:BBTreeMap<String, usize> = BBTreeMap::new();

	let mut Rows:Vec<String> = Vec::new();

	for Each in Found {
		let Name = Intern(&mut Names, &mut Name_Index, &Each.Name);

		let mut Path_IDs:Vec<usize> = Vec::new();

		for Path in &Each.EmittedFrom {
			let Path_ID = match Path_Index.get(Path) {
				Some(At) => *At,

				None => {
					let At = Paths.len();

					let Segment_IDs:Vec<String> = Path
						.split('/')
						.map(|Segment| {
							Intern(&mut Segments, &mut Segment_Index, Segment)
								.to_string()
						})
						.collect();

					Paths.push(format!("\t[{}],", Segment_IDs.join(", ")));

					Path_Index.insert(Path.clone(), At);

					At
				},
			};

			Path_IDs.push(Path_ID);
		}

		let DomMirror = Intern(
			&mut DomMirrors,

			&mut DomMirror_Index,

			&Each.DomMirror,
		);

		Rows.push(format!(
			"\t[{}, [{}], {}, {}],",

			Name,

			Path_IDs
				.iter()
				.map(ToString::to_string)
				.collect::<Vec<String>>()
				.join(", "),

			u8::from(Each.ListenedFromSky),

			DomMirror,
		));
	}

	let Segment_Lines:Vec<String> =
		Segments.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let Name_Lines:Vec<String> =
		Names.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let DomMirror_Lines:Vec<String> =
		DomMirrors.iter().map(|Each| format!("\t{},", Quote(Each))).collect();

	let Count = Found.len().to_string();

	let Segments_Text = Segment_Lines.join("\n");

	let Paths_Text = Paths.join("\n");

	let Names_Text = Name_Lines.join("\n");

	let DomMirrors_Text = DomMirror_Lines.join("\n");

	let Rows_Text = Rows.join("\n");

	let Rendered = ::Generator::Render::Template::Fill(
		super::Constants::Template::Const,

		&[
			("SEGMENTS", Segments_Text.as_str()),

			("PATHS", Paths_Text.as_str()),

			("NAMES", Names_Text.as_str()),

			("DOMMIRRORS", DomMirrors_Text.as_str()),

			("ROWS", Rows_Text.as_str()),

			("COUNT", Count.as_str()),
		],
	);

	Ok(Rendered)
}

/// Intern one string in the shared pool, returning its index.
fn Intern(
	Pool:&mut Vec<String>,

	Index:&mut BBTreeMap<String, usize>,

	Text:&str,
) -> usize {

	if let Some(At) = Index.get(Text) {
		return *At;
	}

	let At = Pool.len();

	Pool.push(Text.to_string());

	Index.insert(Text.to_string(), At);

	At
}

/// Quote one string as a JSON/TypeScript string literal.
fn Quote(Text:&str) -> String {

	serde_json::to_string(Text).unwrap_or_else(|_| "\"\"".to_string())
}

use bbtree::unsync::BBTreeMap;

use ::DeriveSkyChannel::SkyChannel::Project::Channel;

use ::Generator::Runtime::Error::Result::ErrorResultType;
