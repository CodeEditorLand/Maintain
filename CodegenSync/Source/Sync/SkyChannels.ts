// Mirror of every `Mountain.emit("sky://...")` call site, plus
// whether Sky has a listener installed for it.

// Shared string pool for the EmittedFrom path segments (index 0 = "").
const SkyChannelSegments: readonly string[] = [__LAND_TEMPLATE_SEGMENTS__];

// Every distinct EmittedFrom path as a list of segment indices.
const SkyChannelPaths: readonly (readonly number[])[] = [
	__LAND_TEMPLATE_PATHS__,
];

// Every channel wire name, in row order.
const SkyChannelNames = [__LAND_TEMPLATE_NAMES__] as const;

// Every generated DOM mirror event name, in row order.
const SkyChannelDomMirrors: readonly string[] = [__LAND_TEMPLATE_DOMMIRRORS__];

// Positional rows: [Name index, EmittedFrom path indices, ListenedFromSky, DomMirror index].
const SkyChannelRowValues = [__LAND_TEMPLATE_ROWS__] as const;

export type SkyChannelName = (typeof SkyChannelNames)[number];

interface SkyChannelRow {
	readonly Name: SkyChannelName;

	readonly EmittedFrom: readonly string[];

	readonly ListenedFromSky: boolean;

	readonly DomMirror: string;
}

const SkyChannelPath = (Index: number): string =>
	SkyChannelPaths[Index]!.map((Each) => SkyChannelSegments[Each]!).join("/");

const DecodeSkyChannelRow = (
	Values: (typeof SkyChannelRowValues)[number],
): SkyChannelRow => ({
	DomMirror: SkyChannelDomMirrors[Values[3]]!,

	EmittedFrom: Values[1].map(SkyChannelPath),

	ListenedFromSky: Values[2] === 1,

	Name: SkyChannelNames[Values[0]]!,
});

export const SkyChannels: readonly SkyChannelRow[] =
	SkyChannelRowValues.map(DecodeSkyChannelRow);

export const SkyChannelCount = __LAND_TEMPLATE_COUNT__;
