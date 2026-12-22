// Mirror of every `Mountain.emit("sky://...")` call site, plus
// whether Sky has a listener installed for it.

export type SkyChannelName = __NAMES__;

export const SkyChannels: ReadonlyArray<{

	Name: SkyChannelName;

	EmittedFrom: ReadonlyArray<string>;

	ListenedFromSky: boolean;
}> = __ROWS__;

export const SkyChannelCount = __COUNT__;
