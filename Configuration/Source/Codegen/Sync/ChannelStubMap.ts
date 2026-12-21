// TS mirror of `IPC::ChannelStub::Table` in __SOURCE__ (single source of truth; add entries there, never here).

export type StubRow = { Channel: string; Methods: Record<string, unknown> };

export const StubRows: ReadonlyArray<StubRow> = [/* __ROWS__ */];

/** Turn `{"__Stub":"Undefined"}` / `{"__Stub":"Resolved","Value":...}` back 
 * into `undefined` and a settled Promise. */
function HydrateValue(Value: unknown): unknown {

	if (Value === null || typeof Value !== "object") return Value;

	if (Array.isArray(Value)) return Value.map(HydrateValue);

	const Obj: Record<string, unknown> = Value as Record<string, unknown>;

	if (Obj["__Stub"] === "Undefined") return undefined;

	if (Obj["__Stub"] === "Resolved") return Promise.resolve(HydrateValue(Obj["Value"]));

	const Out: Record<string, unknown> = {};

	for (const [Key, Each] of Object.entries(Obj)) Out[Key] = HydrateValue(Each);

	return Out;
}

/** The hydrated stub table: channel id → method → value. */
export function HydrateStub(
	Rows: ReadonlyArray<StubRow> = StubRows,
): Record<string, Record<string, unknown>> {

	const Out: Record<string, Record<string, unknown>> = {};

	for (const Row of Rows) {
		Out[Row.Channel] = HydrateValue(Row.Methods) as Record<string, unknown>;
	}

	return Out;
}
