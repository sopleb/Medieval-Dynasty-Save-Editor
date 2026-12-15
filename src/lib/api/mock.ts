// ============================================================================
//  DEV-ONLY MOCK BACKEND
//  Used only when the UI runs in a plain browser (no __TAURI_INTERNALS__), e.g. `pnpm dev` and a
//  regular browser for screenshots. Loaded through a dynamic import from client.ts, so it never
//  ships. It holds one made-up village with undo/redo and a pending-changes list.
// ============================================================================

import type { AppStatus, BackupEntry, CatalogItem, Npc, Relations, Hit, Item, ListKey, Player, SaveResult, SaveSlot, SaveView, Seg, TreeNode } from './types';

const now = Date.now();

const cat = (id: string, name: string, category: string, full: number | null, durability = false, dlc = 'NONE'): CatalogItem => ({
  id,
  name,
  category,
  subCategory: 'None',
  weight: 1,
  price: 1,
  dlc,
  full,
  durability,
  freshness: category === 'Consumable'
});
const P1 = '76561198000000001_+_|00a1';
const P2 = '76561198000000002_+_|00b2';
const npc = (index: number, name: string, female: boolean, age: number, village: number, coop: Record<string, number> = {}): Npc => ({
  index,
  id: `NPC_${index}`,
  name,
  female,
  age,
  village,
  mood: (index * 3.7) % 13,
  affection: 0,
  coop,
  partner: null,
  mother: null,
  father: null,
  siblings: [],
  children: [],
  candidates: [],
  pregnant: false,
  story: false,
  vendor: false
});
const npcs: Npc[] = [
  npc(0, 'Matylda', true, 27, 0, { [P1]: 36 }),
  npc(1, 'Bolelut', false, 24, 0, { [P1]: 36, [P2]: 12 }),
  npc(2, 'Poznan', false, 20, 1, { [P1]: 20 }),
  npc(3, 'Ludomila', true, 27, 3),
  npc(4, 'Bogudan', false, 31, 3),
  npc(5, 'Jarek', false, 6, 3),
  npc(6, 'Dobroniega', true, 22, 0)
];
npcs[3].partner = { index: 4, name: 'Bogudan' };
npcs[4].partner = { index: 3, name: 'Ludomila' };
npcs[3].children = npcs[4].children = [{ index: 5, name: 'Jarek' }];
npcs[5].mother = { index: 3, name: 'Ludomila' };
npcs[5].father = { index: 4, name: 'Bogudan' };
npcs[0].candidates = [{ npc: { index: 1, name: 'Bolelut' }, matchScore: 0.48 }];
npcs[3].pregnant = true;
const relations = (): Relations => ({
  multiplayer: true,
  players: [
    { netId: P1, steamId: '76561198000000001', label: 'Wenzel' },
    { netId: P2, steamId: '76561198000000002', label: 'Player …0002' }
  ],
  npcs: structuredClone(npcs)
});

const CATALOG: CatalogItem[] = [
  cat('Shirt_A', 'Linen Shirt', 'Clothes', 1000, true),
  cat('SimpleShoes', 'Simple Shoes', 'Clothes', 200, true),
  cat('Pants', 'Linen Pants', 'Clothes', 500, true),
  cat('IronAxe', 'Iron Axe', 'Tools', 1500, true),
  cat('BronzeAxe', 'Bronze Axe', 'Tools', 5000, true),
  cat('Bow', 'Bow', 'Tools', 1000, true),
  cat('StoneArrow', 'Stone Arrow', 'Tools', 30),
  cat('Coin', 'Coin', 'Misc', 1000),
  cat('Firewood', 'Firewood', 'Crafting', 1000),
  cat('DriedMeat', 'Dried Meat', 'Consumable', 600),
  cat('Potion_Heal1', 'Healing Potion', 'Consumable', 1000),
  cat('Stick', 'Stick', 'Crafting', 1000),
  cat('Straw', 'Straw', 'Crafting', 1000),
  cat('Rock', 'Stone', 'Crafting', 1000),
  cat('Plank', 'Plank', 'Crafting', 1000),
  cat('HunterCrossbow', 'Hunter Crossbow', 'Tools', 2000, true, 'Hunter')
];
const PATH = '/home/you/.steam/steam/steamapps/compatdata/1129580/pfx/drive_c/users/steamuser/AppData/Local/Medieval_Dynasty/Saved/SaveGames/Save001.sav';

const line = (id: string, n: number, cond = 1000, eq = 0, slot = -1) => `${id} ${n} 0 ${eq} 0 ${slot} 1000 1000 0 ${cond} 0`;
const sline = (id: string, n: number) => `${id} ${n} 0 1000 1000 0 1000 0`;

function items(lines: string[], player: boolean): Item[] {
  return lines.map((l, index) => {
    const t = l.split(' ');
    const c = Number(t[player ? 9 : 6]);
    const unit = t[0] === 'Coin' ? 10 : 1;
    const FULL: Record<string, number> = { Shirt_A: 1000, SimpleShoes: 200, Pants: 500, IronAxe: 1500, Bow: 1000, StoneArrow: 30, DriedMeat: 600, Firewood: 1000 };
    return {
      index,
      id: t[0],
      name: CATALOG.find((c) => c.id === t[0])?.name ?? t[0],
      category: CATALOG.find((c) => c.id === t[0])?.category ?? null,
      durability: !!CATALOG.find((c) => c.id === t[0])?.durability,
      count: Number(t[1]),
      unit,
      condition: Number.isFinite(c) ? c : null,
      full: FULL[t[0]] ?? null,
      owner: Number(t[player ? 10 : 7]) || 0,
      equipped: player && t[3] === '1',
      line: l
    };
  });
}

interface Doc {
  players: { name: string; sex: string; age: number; stats: Record<string, number>; skills: [number, number, number, number[]][]; inv: string[] }[];
  reputation: number;
  tech: number[];
  time: { year: number; day: number; hour: number; minute: number };
  settings: Record<string, number>;
  res: string[];
  food: string[];
}

const SKILLS = [
  ['E', 'Extraction'],
  ['H', 'Hunting'],
  ['F', 'Farming'],
  ['D', 'Diplomacy'],
  ['S', 'Survival'],
  ['C', 'Crafting']
] as const;
const SETTINGS: [string, string, string, 'bool' | 'float' | 'int'][] = [
  ['XPGainMultiplier', 'XP gain', 'x', 'float'],
  ['TechnologyGainMultiplier', 'Technology gain', 'x', 'float'],
  ['DynastyReputationGainMultiplier', 'Reputation gain', 'x', 'float'],
  ['DaysPerSeason', 'Days per season', 'days', 'int'],
  ['NPCNeeds_FoodMultiplier', 'Villager food needs', 'x', 'float'],
  ['NPCNeeds_WaterMultiplier', 'Villager water needs', 'x', 'float'],
  ['NPCNeeds_WoodMultiplier', 'Villager wood needs', 'x', 'float'],
  ['BanditsDamageMultiplier', 'Bandit damage', 'x', 'float'],
  ['AnimalsHPMultiplier', 'Animal health', 'x', 'float'],
  ['AnimalsDamageMultiplier', 'Animal damage', 'x', 'float'],
  ['WeaponDurabilityMultiplier', 'Weapon wear', 'x', 'float'],
  ['ArmorDurabilityMultiplier', 'Armour wear', 'x', 'float'],
  ['UnlimitedWeight', 'Unlimited carry weight', '', 'bool'],
  ['FastCrafting', 'Fast crafting', '', 'bool'],
  ['FastBuilding', 'Fast building', '', 'bool'],
  ['StopSpoilForDroppedItems', "Dropped items don't spoil", '', 'bool']
];

let doc: Doc = {
  players: [
    {
      name: 'Wenzel',
      sex: 'Male',
      age: 21,
      stats: { Health: 0.82, Stamina: 1, Food: 0.41, Water: 0.36 },
      skills: [
        [4, 812.5, 1, [2, 1, 0, 0, 0, 0, 0, 0, 0, 0]],
        [3, 420, 0, [1, 1, 1, 0, 0, 0, 0, 0, 0, 0]],
        [2, 96.3, 2, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
        [5, 1290, 0, [3, 1, 0, 1, 0, 0, 0, 0, 0, 0]],
        [6, 1544.2, 3, [3, 0, 2, 1, 0, 0, 0, 0, 0, 0]],
        [2, 140, 0, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0]]
      ],
      inv: [
        line('Shirt_A', 1, 836, 1),
        line('SimpleShoes', 1, 145, 1),
        line('Pants', 1, 391, 1),
        line('IronAxe', 1, 612, 1, 1),
        line('Bow', 1, 809, 1, 4),
        line('StoneArrow', 42, 50),
        line('Coin', 18405),
        line('Firewood', 12),
        line('DriedMeat', 21, 600),
        line('Potion_Heal1', 3),
        line('Stick', 258),
        line('BronzeAxe', 1, 5000).replace(/ 0$/, ' 3'),
        line('Straw', 156)
      ]
    },
    {
      name: 'Dobrava',
      sex: 'Female',
      age: 19,
      stats: { Health: 0.3, Stamina: 0.92, Food: 0.75, Water: 0.6 },
      skills: [
        [7, 2210, 2, [3, 2, 1, 1, 0, 0, 0, 0, 0, 0]],
        [2, 220, 0, [0, 0, 2, 1, 0, 0, 0, 0, 0, 0]],
        [1, 36.3, 0, [1, 0, 0, 0, 0, 0, 0, 0, 0, 0]],
        [3, 114.4, 0, [3, 0, 0, 1, 0, 0, 0, 0, 0, 0]],
        [8, 1504.8, 1, [3, 0, 0, 1, 2, 0, 0, 1, 0, 0]],
        [3, 316.4, 0, [3, 0, 0, 0, 0, 0, 0, 0, 0, 0]]
      ],
      inv: [line('Shirt_A', 1, 968, 1), line('WoodenHoe', 1, 306, 1, 5), line('Salt', 95), line('Coin', 6890), line('Feather', 95), line('Leather', 16)]
    }
  ],
  reputation: 2100,
  tech: [406730, 157860, 6170, 202200],
  time: { year: 2, day: 12, hour: 8, minute: 50 },
  settings: Object.fromEntries(SETTINGS.map(([k, , , kind]) => [k, kind === 'bool' ? 1 : kind === 'int' ? 10 : 1])),
  res: [sline('Plank', 48), sline('Log', 22), sline('Stone', 140), sline('Clay', 18), sline('IronIngot', 6), sline('Rope', 9)],
  food: [sline('Bread', 14), sline('Carrot', 60), sline('BucketWithWater', 8), sline('Porridge', 5)]
};

let disk = structuredClone(doc);
let undo: { label: string; key?: string; before: Doc }[] = [];
let redo: { label: string; before: Doc }[] = [];
let revision = 0;

function player(d: Doc, index: number): Player {
  const p = d.players[index];
  const inventory = items(p.inv, true);
  return {
    index,
    name: p.name,
    id: index ? '308d1fb96838c9498172997715ad381c' : '8c1bbced33561d4d899b079644935001',
    sex: p.sex,
    age: p.age,
    coins: inventory.filter((i) => i.id === 'Coin').reduce((a, i) => a + i.count, 0) / 10,
    stats: Object.entries(p.stats).map(([key, value]) => ({ key, label: key, value })),
    skills: SKILLS.map(([code, name], i) => ({ code, name, level: p.skills[i][0], xp: p.skills[i][1], points: p.skills[i][2], talents: p.skills[i][3] })),
    inventory
  };
}

function view(): SaveView {
  const d = doc;
  const known = new Set<string>();
  for (const l of [...d.players.flatMap((p) => p.inv), ...d.res, ...d.food]) known.add(l.split(' ')[0]);
  return {
    path: PATH,
    file: 'Save001.sav',
    saveName: 'Hollowmere',
    gameVersion: '2.7.0.5',
    multiplayer: true,
    savedAt: now - 3600_000,
    revision,
    players: d.players.map((_, i) => player(d, i)),
    village: {
      reputation: d.reputation,
      technology: d.tech,
      time: d.time,
      settings: SETTINGS.map(([key, label, unit, kind]) => ({ key, label, unit, kind, value: d.settings[key] })),
      villagers: 23,
      buildings: 14,
      animals: 9,
      resourceStorage: items(d.res, false),
      foodStorage: items(d.food, false)
    },
    knownItems: [...known].sort(),
    changes: undo.map((u) => u.label),
    canUndo: undo.length > 0,
    canRedo: redo.length > 0,
    diskChanged: false
  };
}

function change(label: string, key: string | undefined, fn: (d: Doc) => void) {
  const before = structuredClone(doc);
  fn(doc);
  const last = undo[undo.length - 1];
  if (key && last?.key === key && redo.length === 0) last.label = label;
  else undo.push({ label, key, before });
  redo = [];
  return view();
}

const setField = (l: string, at: number, v: number) => l.split(' ').map((t, i) => (i === at ? String(v) : t)).join(' ');
const listOf = (d: Doc, k: ListKey) => (k.kind === 'player' ? d.players[k.index].inv : k.kind === 'resources' ? d.res : d.food);
const who = (k: ListKey) => (k.kind === 'player' ? doc.players[k.index].name : k.kind === 'resources' ? 'resource storage' : 'food storage');

// A small fake tree for the All values page.
function treeOf(): TreeNode[] {
  const n = (path: Seg[], label: string, kind: string, value: string | null, children: number | null = null, detail = ''): TreeNode => ({
    path,
    editPath: value !== null ? path : null,
    label,
    fullName: label,
    kind,
    detail,
    value,
    children
  });
  return [
    n(['Time'], 'Time', 'Struct', null, 4, 'ST_Time'),
    n(['DynastyReputation'], 'DynastyReputation', 'Int', String(doc.reputation)),
    n(['Version'], 'Version', 'Str', '2.7.0.5'),
    n(['Multi_PlayersData'], 'Multi_PlayersData', 'Array', null, doc.players.length, 'ST_SAVE_Player'),
    n(['TaxData'], 'TaxData', 'Str', '3735 0 0'),
    n(['DaysPerSeason'], 'DaysPerSeason', 'Int', String(doc.settings.DaysPerSeason)),
    n(['UnlimitedWeight'], 'UnlimitedWeight', 'Bool', doc.settings.UnlimitedWeight ? 'true' : 'false'),
    n(['MoonPhase'], 'MoonPhase', 'Float', '14')
  ];
}

const backups: BackupEntry[] = [
  { path: '/home/you/.local/share/com.sopleb.reeve/backups/Save001/Save001.sav.20261214-201502.sav', label: '2026-12-14 20:15:02', modified: now - 86400_000, size: 4_242_580, players: ['Wenzel', 'Dobrava'], reputation: 1800 }
];

export async function handle(cmd: string, a: Record<string, any>): Promise<unknown> {
  await new Promise((r) => setTimeout(r, 40));
  switch (cmd) {
    case 'app_status':
      return { version: '0.1.0-dev', gameRunning: false, backupDir: '/home/you/.local/share/com.sopleb.reeve/backups', saveDirs: [PATH] } satisfies AppStatus;
    case 'relations':
      return relations();
    case 'set_affection':
      return change(`${npcs[a.npc].name}: affection ${a.value}`, `aff.${a.npc}.${a.netId}`, () => {
        if (a.netId) npcs[a.npc].coop[a.netId] = Math.max(0, Math.min(100, a.value));
        else npcs[a.npc].affection = a.value;
      });
    case 'set_mood':
      return change(`${npcs[a.npc].name}: mood ${a.value}`, `mood.${a.npc}`, () => (npcs[a.npc].mood = a.value));
    case 'item_catalog':
      return CATALOG;
    case 'list_saves':
      return [
        { path: PATH, file: 'Save001.sav', source: 'proton', folder: '', saveName: 'Hollowmere', multiplayer: true, players: doc.players.map((p) => p.name), year: doc.time.year, day: doc.time.day, reputation: doc.reputation, gameVersion: '2.7.0.5', modified: now - 3600_000, size: 4_245_638, error: null },
        { path: PATH.replace('Save001', 'Autosave_Hollowmere'), file: 'Autosave_Hollowmere.sav', source: 'proton', folder: '', saveName: 'Autosave_Hollowmere', multiplayer: true, players: ['Wenzel', 'Dobrava'], year: 2, day: 11, reputation: 2050, gameVersion: '2.7.0.5', modified: now - 7200_000, size: 4_228_067, error: null },
        { path: PATH.replace('Save001', 'Save000'), file: 'Save000.sav', source: 'proton', folder: '', saveName: 'Save000', multiplayer: false, players: ['Wenzel'], year: 1, day: 3, reputation: 140, gameVersion: '2.6.1.2', modified: now - 86400_000 * 9, size: 3_759_847, error: null }
      ] satisfies SaveSlot[];
    case 'open_save':
    case 'reload_save':
    case 'get_view':
      return view();
    case 'close_save':
      return null;
    case 'set_player_name':
      return change(`${doc.players[a.player].name}: renamed to ${a.name}`, `p${a.player}.name`, (d) => (d.players[a.player].name = a.name));
    case 'set_stat':
      return change(`${doc.players[a.player].name}: ${a.key} ${Math.round(a.value * 100)}%`, `p${a.player}.stat.${a.key}`, (d) => (d.players[a.player].stats[a.key] = a.value));
    case 'set_skill': {
      const i = SKILLS.findIndex(([c]) => c === a.code);
      const f = a.field === 'level' ? 0 : a.field === 'xp' ? 1 : 2;
      return change(`${doc.players[a.player].name}: ${SKILLS[i][1]} ${a.field} ${a.value}`, `p${a.player}.${a.code}.${a.field}`, (d) => (d.players[a.player].skills[i][f] = a.value));
    }
    case 'set_talent': {
      const i = SKILLS.findIndex(([c]) => c === a.code);
      return change(`${doc.players[a.player].name}: ${SKILLS[i][1]} talent ${a.slot + 1} at rank ${a.value}`, `p${a.player}.t.${a.code}.${a.slot}`, (d) => (d.players[a.player].skills[i][3][a.slot] = a.value));
    }
    case 'set_coins':
      return change(`${doc.players[a.player].name}: coins ${a.coins}`, `p${a.player}.coins`, (d) => {
        const inv = d.players[a.player].inv.filter((l) => !l.startsWith('Coin '));
        if (a.coins > 0) inv.push(line('Coin', Math.round(a.coins * 10)));
        d.players[a.player].inv = inv;
      });
    case 'edit_item':
      return change(`${who(a.list)}: ${listOf(doc, a.list)[a.index].split(' ')[0]} edited`, `item.${JSON.stringify(a.list)}.${a.index}`, (d) => {
        const l = listOf(d, a.list);
        if (a.count === 0) l.splice(a.index, 1);
        else {
          if (a.line) l[a.index] = a.line;
          if (a.count) l[a.index] = setField(l[a.index], 1, a.count);
          if (a.condition !== null && a.condition !== undefined) l[a.index] = setField(l[a.index], a.list.kind === 'player' ? 9 : 6, a.condition);
        }
      });
    case 'clear_stolen':
      return change(`${who(a.list)}: stolen items made yours`, undefined, (d) => {
        const l = listOf(d, a.list);
        for (let i = 0; i < l.length; i++) l[i] = l[i].replace(/ -?\d+$/, ' 0');
      });
    case 'repair_all':
      return change(`${who(a.list)}: repaired all`, undefined, (d) => {
        const l = listOf(d, a.list);
        const at = a.list.kind === 'player' ? 9 : 6;
        for (let i = 0; i < l.length; i++) l[i] = setField(l[i], at, 1000);
      });
    case 'remove_item':
      return change(`${who(a.list)}: removed ${listOf(doc, a.list)[a.index].split(' ')[0]}`, undefined, (d) => listOf(d, a.list).splice(a.index, 1));
    case 'add_item':
      return change(`${who(a.list)}: added ${a.count} ${a.id}`, undefined, (d) => {
        const l = listOf(d, a.list);
        const at = l.findIndex((x) => x.split(' ')[0] === a.id);
        if (at >= 0) l[at] = setField(l[at], 1, Number(l[at].split(' ')[1]) + a.count);
        else l.push(a.list.kind === 'player' ? line(a.id, a.count) : sline(a.id, a.count));
      });
    case 'set_reputation':
      return change(`Dynasty reputation ${a.value}`, 'rep', (d) => (d.reputation = a.value));
    case 'set_technology':
      return change(`Technology ${a.slot + 1}: ${a.value}`, `tech${a.slot}`, (d) => (d.tech[a.slot] = a.value));
    case 'set_time':
      return change(`${a.field} ${a.value}`, `time.${a.field}`, (d) => ((d.time as Record<string, number>)[a.field] = a.value));
    case 'set_setting':
      return change(`${a.key}: ${a.value}`, `s.${a.key}`, (d) => (d.settings[a.key] = a.value));
    case 'tree_children':
      return a.path.length === 0 ? treeOf() : [];
    case 'tree_search':
      return treeOf()
        .filter((n) => n.label.toLowerCase().includes(String(a.query).toLowerCase()))
        .map((node) => ({ trail: '', node })) satisfies Hit[];
    case 'set_value':
      return change(`${a.path.join(' › ')} = ${a.text}`, `v.${JSON.stringify(a.path)}`, (d) => {
        if (a.path[0] === 'DynastyReputation') d.reputation = Number(a.text);
      });
    case 'undo': {
      const u = undo.pop();
      if (!u) throw new Error('Nothing to undo.');
      redo.push({ label: u.label, before: structuredClone(doc) });
      doc = u.before;
      return view();
    }
    case 'redo': {
      const r = redo.pop();
      if (!r) throw new Error('Nothing to redo.');
      undo.push({ label: r.label, before: structuredClone(doc) });
      doc = r.before;
      return view();
    }
    case 'discard':
      doc = structuredClone(disk);
      undo = [];
      redo = [];
      return view();
    case 'save':
      disk = structuredClone(doc);
      undo = [];
      redo = [];
      revision++;
      return { path: PATH, backupPath: backups[0].path, bytes: 4_245_638 } satisfies SaveResult;
    case 'list_backups':
      return backups;
    case 'restore_backup':
      return change('Restored backup 2026-12-14 20:15:02', undefined, (d) => (d.reputation = 1800));
    case 'reveal_path':
      return null;
  }
  throw new Error(`mock: unknown command ${cmd}`);
}
