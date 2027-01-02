//! # Contract::Tests::Support::Upstream_Sample: the authoritative upstream interface and tuple source text

/// Authoritative upstream interface and tuple source text for the sample pins.
pub(crate) const Const: &str = "export interface SampleDTO {\n\treadonly id: string;\n\tcount?: number;\n}\n\nexport type SampleTuple = [\n\tnumber /*handle*/,\n\tSampleDTO[] /*items*/,\n];\n";
