export const HOTKEY = 'Ctrl+Shift+O';
export const OBS_PORT = 47820;
export const OBS_URL = `http://127.0.0.1:${OBS_PORT}/`;

export type Phase = 'hidden' | 'launched' | 'draft' | 'shop' | 'recap';
export type Block = 'deck' | 'draft' | 'shop' | 'recap' | 'session';
export type Blocks = Record<Block, boolean>;
export type Options = { enabled: boolean; obs: boolean; blocks: Blocks };
export type Row = {
	id: string;
	name: string | null;
	rarity: string | null;
	image: string | null;
	games: number;
	rate: number;
	winRate: number | null;
};
export type Stats = { games: number; all: boolean; talents: Row[]; tox: Row[] };
export type Card = {
	id: string;
	name: string | null;
	element: string | null;
	image: string;
	stats: Stats | null;
};
export type Recap = {
	ranked: boolean;
	win: boolean | null;
	delta: number | null;
	stars: number | null;
};
export type Session = { wins: number; losses: number; net: number; stars: number | null };
export type OverlayState = {
	phase: Phase;
	interactive: boolean;
	dismissed: boolean;
	lang: string;
	blocks: Blocks;
	deck: Card[] | null;
	recap: Recap | null;
	session: Session;
};
export type Choice = { cards: Card[]; name: string | null; current: boolean };

export const BLOCKS: Block[] = ['deck', 'draft', 'shop', 'recap', 'session'];
const DECK_BLOCKS: Block[] = ['deck', 'draft', 'shop'];

const PHASES: Record<Phase, Block[]> = {
	hidden: [],
	launched: ['deck', 'session'],
	draft: ['draft', 'session'],
	shop: ['shop', 'session'],
	recap: ['recap', 'session']
};

export function shown(state: OverlayState, obs: boolean): Block[] {
	if (!obs) return state.interactive || state.dismissed ? [] : PHASES[state.phase];
	return BLOCKS.filter(
		(block) =>
			state.blocks[block] &&
			(block === 'deck' || block === 'session' || PHASES[state.phase].includes(block)) &&
			(state.deck !== null || !DECK_BLOCKS.includes(block))
	);
}
