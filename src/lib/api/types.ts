// The UI ↔ Rust contract. Mirrors the Serialize types in src-tauri/src (camelCase).

export type SaveSource = 'local' | 'proton' | 'manual';

export interface AppStatus {
  version: string;
  gameRunning: boolean;
  backupDir: string;
  saveDirs: string[];
}

export interface SaveSlot {
  path: string;
  file: string;
  source: SaveSource;
  folder: string;
  saveName: string | null;
  multiplayer: boolean;
  players: string[];
  year: number | null;
  day: number | null;
  reputation: number | null;
  gameVersion: string | null;
  modified: number;
  size: number;
  error: string | null;
}

export interface Stat {
  key: string;
  label: string;
  /** 0..1 */
  value: number;
}

export interface Skill {
  code: string;
  name: string;
  level: number;
  xp: number;
  points: number;
  talents: number[];
}

export interface Item {
  index: number;
  id: string;
  /** English name from the item table, or the id spelled out. */
  name: string;
  category: string | null;
  /** Condition is durability (tools, clothes) rather than a fixed per-type value. */
  durability: boolean;
  /** As stored; the game shows count / unit. */
  count: number;
  /** Stored units per item: 10 for coins (kept in tenths), else 1. */
  unit: number;
  /** Durability for tools and clothes; a fixed per-type value for food and arrows. */
  condition: number | null;
  /** A new one's condition (from other villages' stock in this save), if known. */
  full: number | null;
  /** 0 is yours; anything else belongs to another village and shows as stolen. */
  owner: number;
  equipped: boolean;
  line: string;
}

/** One row of the bundled item table. */
export interface CatalogItem {
  id: string;
  name: string;
  category: string;
  subCategory: string;
  weight: number;
  price: number;
  dlc: string;
  full: number | null;
  durability: boolean;
  freshness: boolean;
}

export interface Player {
  index: number;
  name: string;
  id: string;
  sex: string;
  age: number;
  /** In game coins (689.0), not the stored tenths. */
  coins: number;
  stats: Stat[];
  skills: Skill[];
  inventory: Item[];
}

export interface Setting {
  key: string;
  label: string;
  unit: string;
  kind: 'bool' | 'float' | 'int';
  value: number;
}

export interface GameTime {
  year: number;
  day: number;
  hour: number;
  minute: number;
}

export interface Village {
  reputation: number | null;
  technology: number[] | null;
  time: GameTime | null;
  settings: Setting[];
  villagers: number;
  buildings: number;
  animals: number;
  resourceStorage: Item[] | null;
  foodStorage: Item[] | null;
}

export interface SaveView {
  path: string;
  file: string;
  saveName: string;
  gameVersion: string;
  multiplayer: boolean;
  savedAt: number;
  revision: number;
  players: Player[];
  village: Village;
  knownItems: string[];
  changes: string[];
  canUndo: boolean;
  canRedo: boolean;
  diskChanged: boolean;
}

export type ListKey = { kind: 'player'; index: number } | { kind: 'resources' } | { kind: 'food' };

/** Path step: array/map index, property name, or '@k' / '@v' inside a map entry. */
export type Seg = number | string;

export interface TreeNode {
  path: Seg[];
  editPath: Seg[] | null;
  label: string;
  fullName: string;
  kind: string;
  detail: string;
  value: string | null;
  children: number | null;
}

export interface Hit {
  trail: string;
  node: TreeNode;
}

export interface SaveResult {
  path: string;
  backupPath: string;
  bytes: number;
}

export interface BackupEntry {
  path: string;
  label: string;
  modified: number;
  size: number;
  players: string[];
  reputation: number | null;
}

export interface PlayerRef {
  netId: string;
  steamId: string;
  label: string;
}

export interface NpcRef {
  index: number;
  name: string;
}

export interface Npc {
  index: number;
  id: string;
  name: string;
  female: boolean;
  age: number;
  /** 0 your village, 1 no village, 3+ other villages. */
  village: number;
  mood: number;
  /** Single-player affection. */
  affection: number;
  /** Multiplayer affection by player net id; absent = never talked. */
  coop: Record<string, number>;
  partner: NpcRef | null;
  mother: NpcRef | null;
  father: NpcRef | null;
  siblings: NpcRef[];
  children: NpcRef[];
  candidates: { npc: NpcRef; matchScore: number }[];
  pregnant: boolean;
  story: boolean;
  vendor: boolean;
}

export interface Relations {
  multiplayer: boolean;
  players: PlayerRef[];
  npcs: Npc[];
}

export type WatchEvent = { kind: 'reloaded'; view: SaveView } | { kind: 'conflict'; path: string; pending: number };
