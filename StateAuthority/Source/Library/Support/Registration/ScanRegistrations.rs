//! # StateAuthority::Support::Registration::ScanRegistrations: scan every Register call as raw token, channel and handler

/// Scan every `Register(...)` / `GatedRegister(...)` call as
/// `(raw token, normalized channel, handler)`.
///
/// Literal channels and `SkyEvent.<Name>` tokens stay as written. A generated
/// adapter channel property (`Sky<Family>Adapter.<Key>Channel`) resolves
/// through the authored SkyBridgeAdapters policy channel rows to its
/// `SkyEvent.<Name>` token (or channel string when the row has no SkyEvent);
/// an adapter channel property absent from the policy is refused.
pub(crate) fn Fn(
	Source: &str,

	AdapterChannels: &BBTreeMap<(String, String), String>,
) -> Result<Vec<(String, String, String)>, String> {
	let mut Out = Vec::new();

	let mut Index = 0usize;

	while let Some(Relative) = Source[Index..].find("Register(") {
		let mut Pos = Index + Relative + "Register(".len();

		while Pos < Source.len() && Source.as_bytes()[Pos].is_ascii_whitespace()
		{
			Pos += 1;
		}

		let Rest = &Source[Pos..];

		let (Token, Length) = if Rest.starts_with('"') {
			let Some(End) = Rest[1..].find('"') else {
				break;
			};

			(Rest[1..1 + End].to_string(), End + 2)
		} else if Rest.starts_with("SkyEvent.") {
			let Name = IdentifierAt(Rest, "SkyEvent.".len());

			(format!("SkyEvent.{Name}"), "SkyEvent.".len() + Name.len())
		} else {
			let Receiver = IdentifierAt(Source, Pos);

			let After = Pos + Receiver.len();

			let Property = if Receiver.starts_with("Sky")
				&& Receiver.ends_with("Adapter")
				&& Source.as_bytes().get(After) == Some(&b'.')
			{
				IdentifierAt(Source, After + 1)
			} else {
				String::new()
			};

			if Property.ends_with("Channel") {
				let Reference = format!("{Receiver}.{Property}");

				match ResolveAdapterChannel(&Reference, AdapterChannels) {
					Some(Resolved) => {
						(Resolved, Receiver.len() + 1 + Property.len())
					},

					None => {
						return Err(format!(
							"state-authority: unresolved generated adapter channel reference {Reference}"
						));
					},
				}
			} else {
				Index = (Pos + 1).min(Source.len());

				continue;
			}
		};

		let mut Tail = Pos + Length;

		while Tail < Source.len()
			&& Source.as_bytes()[Tail].is_ascii_whitespace()
		{
			Tail += 1;
		}

		let Handler = if Tail < Source.len() && Source.as_bytes()[Tail] == b','
		{
			Tail += 1;

			while Tail < Source.len()
				&& Source.as_bytes()[Tail].is_ascii_whitespace()
			{
				Tail += 1;
			}

			IdentifierAt(Source, Tail)
		} else {
			String::new()
		};

		Out.push((Token, String::new(), Handler));

		Index = Tail.max(Pos + 1).min(Source.len());
	}

	Ok(Out)
}

use bbtree::unsync::BBTreeMap;

use crate::Support::Policy::ResolveAdapterChannel::Fn as ResolveAdapterChannel;
use crate::Support::Source::IdentifierAt::Fn as IdentifierAt;
