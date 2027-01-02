//! # StateAuthority::Support::Event::DeriveDomMirrorTable: derive the DOMMirrorChannels event mirror table

/// Derive the `DOMMirrorChannels` `SkyEvent.Name -> "cel:*"` table.
pub(crate) fn Fn(Source: &str) -> Vec<(String, String)> {
	let Some(Start) = Source.find("const DOMMirrorChannels") else {
		return Vec::new();
	};

	let Some(Open) = Source[Start..].find('{').map(|At| Start + At) else {
		return Vec::new();
	};

	let Some(Close) = Source[Open..].find("};").map(|At| Open + At) else {
		return Vec::new();
	};

	let Block = &Source[Open..Close];

	let mut Out = Vec::new();

	let mut Index = 0usize;

	while let Some(Relative) = Block[Index..].find("[SkyEvent.") {
		let NameStart = Index + Relative + "[SkyEvent.".len();

		let Name = IdentifierAt(Block, NameStart);

		let AfterName = NameStart + Name.len();

		let Some(Colon) = Block[AfterName..].find(':').map(|At| AfterName + At)
		else {
			break;
		};

		let Rest = Block[Colon + 1..].trim_start();

		let Some(Rest) = Rest.strip_prefix('"') else {
			Index = Colon + 1;

			continue;
		};

		let Some(End) = Rest.find('"') else {
			break;
		};

		Out.push((Name, Rest[..End].to_string()));

		Index = Colon + 1 + (Block[Colon + 1..].len() - Rest.len()) + End + 1;
	}

	Out
}

use crate::Support::Source::IdentifierAt::Fn as IdentifierAt;
