//! # Oracle::Scan::Tree: read every module a source exposes
//!
//! ## Contract
//!
//! - `Fn(Source:&dyn Source) -> Corpus`: run `Module::Parse::Fn` over every
//!   module a `Source` exposes, recording skipped files and ignored extensions.
//!
//! ## Limits
//!
//! - One leaf of `Oracle::Scan`; the parent module owns the shared contract.

use std::path::Path;

use bbtree::unsync::BBTreeMap;

use crate::Oracle::Origin::Source::Trait as Source;
use crate::Oracle::Record::Report::Struct as Report;
use crate::Oracle::Scan::Corpus::Struct as Corpus;
use crate::Oracle::Scan::Skip::Struct as Skip;
use crate::Oracle::Support::LanguageOf::Fn as LanguageOf;

/// Read every module a source exposes.
pub fn Fn(Source:&dyn Source) -> Corpus {
	let mut Out = Corpus {
		Demands:Vec::new(),

		Ignored:BBTreeMap::new(),

		Modules:Vec::new(),

		Origin:Source.Origin(),

		Revision:Source.Revision().to_string(),

		Skipped:Vec::new(),
	};

	let Paths = M!(Take_Ok(Source.Paths(), It, Cause, {
		Out.Skipped.push(Skip { Path:Out.Origin.clone(), Reason:Cause });

		return Out;
	}));

	// Files are read in bounded chunks, then each chunk is parsed on the
	// pool. The parse is the expensive half (an OXC pass per file) and does
	// not touch the source again, so the reads stay sequential and ordered
	// while the CPU work fans out. Chunks keep memory bounded and the merged
	// module/skip order identical to a sequential pass.
	const Chunk:usize = 64;

	let Revision = Source.Revision().to_string();

	for Group in Paths.chunks(Chunk) {
		let mut Item:Vec<Result<(String, String), Skip>> = Vec::new();

		for Relative in Group {
			// A file this scanner has no language for is counted, not skipped:
			// it never was a module, and listing every `.json` in `Skipped`
			// would bury the modules that genuinely failed to parse.
			match LanguageOf(Relative) {
				Ok(_) => {},

				Err(_) => {
					*Out.Ignored
						.entry(
							Path::new(Relative)
								.extension()
								.and_then(|Each| Each.to_str())
								.unwrap_or("")
								.to_ascii_lowercase(),
						)
						.or_insert(0) += 1;

					continue;
				},
			}

			match Source.Read(Relative) {
				Ok(It) => Item.push(Ok((Relative.clone(), It))),

				Err(Cause) => {
					Item.push(Err(Skip { Path:Relative.clone(), Reason:Cause }))
				},
			}
		}

		let Parsed:Vec<(usize, Result<Report, String>)> = {
			let Tasks:Vec<(usize, &String, &String)> = Item
				.iter()
				.enumerate()
				.filter_map(|(Index, Each)| {
					match Each {
						Ok((Relative, Text)) => Some((Index, Relative, Text)),

						Err(_) => None,
					}
				})
				.collect();

			M!(crate::Runtime::Pool::Ordered::Each::Fn(
				&Tasks,

				|(Index, Relative, Text):&(usize, &String, &String)| -> Result<
					(usize, Result<Report, String>),

					std::convert::Infallible,

				> {
					Ok((
						*Index,
						crate::Oracle::Module::Parse::Fn(
							Text.as_str(),
							Relative.as_str(),
							&Revision,
						),
					))
				},
			)
			|> Default)
		};

		let mut ParsedIter = Parsed.into_iter();

		for Each in Item {
			match Each {
				Err(Skip) => Out.Skipped.push(Skip),

				Ok((Relative, _Text)) => {
					match ParsedIter.next() {
						Some((_, Ok(It))) => Out.Modules.push(It),

						Some((_, Err(Cause))) => {
							Out.Skipped
								.push(Skip { Path:Relative, Reason:Cause })
						},

						None => {
							Out.Skipped.push(Skip {
								Path:Relative,
								Reason:String::from(
									"oracle: a module was not parsed",
								),
							})
						},
					}
				},
			}
		}
	}

	Out.Demands.push(
		"A file that was not reported is in Skipped with its reason, never \
		 omitted"
			.to_string(),
	);

	Out.Demands.push(
		"Declarations answer the surface, not reachability: a declared \
		 operation may never be called"
			.to_string(),
	);

	Out.Demands.push(
		"Do not treat this corpus as a Plan or as a qualification".to_string(),
	);

	Out
}
