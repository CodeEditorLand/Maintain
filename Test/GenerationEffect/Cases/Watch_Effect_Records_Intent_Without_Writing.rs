//! # Test::GenerationEffect::Cases::Watch_Effect_Records_Intent_Without_Writing: `Watch` returns the watched path and never creates a file.

#[test]
fn Watch_Effect_Records_Intent_Without_Writing() {

	let Scratch = Scratch::New("watch");

	let At = Scratch.At("Watched.ts");

	let Path = At.display().to_string();

	let Effect = Effect::GenerationEffect::Watch { Path:Path.clone() };

	let Dry = Emit::Apply::Fn(&Effect, true, None).expect("dry watch");

	assert_eq!(Dry.Effect, "Watch");

	assert_eq!(Dry.Path.as_deref(), Some(Path.as_str()));

	assert!(!Dry.Changed);

	assert!(!At.exists());

	let Real = Emit::Apply::Fn(&Effect, false, None).expect("watch");

	assert_eq!(Real.Effect, "Watch");

	assert_eq!(Real.Path.as_deref(), Some(Path.as_str()));

	assert!(!At.exists(), "a watch intent must not create the file");
}

use ::Generator::Codegen::Engine::Emit;

use Store::Build::Generation::Effect;

use crate::Support::Scratch::SupportScratch as Scratch;
