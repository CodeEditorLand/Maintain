/**
 * # Template::EnvironmentLayerDescriptor::Source::Layers::EnvLandReactor: one authored `.env.Land` layer row.
 *
 * @module Template/EnvironmentLayerDescriptor/Source/Layers/EnvLandReactor
 */

pub const Const: Layer = Layer {
			File: r#".env.Land.Reactor"#,

			Chunks: &[
				Chunk::Text(
					r#"# ===========================================================================
# Flavor overlay: Reactor - opt-in Rust reactor/proactor core.
# Enables Mountain's ReactorBackend umbrella, which includes every declared
# Reactor* gate and the ReactorBuild build-script lane. Orthogonal to the
# tier flavors and the Bundled packaging overlay; combine them freely.
#
# LAND_REACTOR_BUILD=1 remains a separate cache/timing switch for the build
# system and is not required to compile the gated runtime.
# ==========================================================================="#,
				),
				Chunk::Entry {
					Key: r#"CargoFeatures"#,

					Value: r#"ReactorBackend"#,

					Active: true,
				},
			],

			Sample: Sample::Absent,
};

use super::super::super::Model::{Chunk, Layer, Sample};
