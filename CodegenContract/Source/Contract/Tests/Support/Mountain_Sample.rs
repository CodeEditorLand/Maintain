//! # Contract::Tests::Support::Mountain_Sample: the authoritative Mountain emitted-key source text

/// Authoritative Mountain emitted-key source text for the sample pins.
pub(crate) const Const: &str = "let _ = Emit(\n\t\"sample/event\",\n\tserde_json::json!({\n\t\t\"count\": &Count,\n\t\t\"id\": &ID,\n\t}),\n);\n";
