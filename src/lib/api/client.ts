// Typed wrappers for every backend command in ./types.ts.
// Inside Tauri the calls go through `invoke`; in a plain browser (dev only) they are routed to
// ./mock.ts, an in-memory backend with a made-up village.

import { invoke as tauriInvoke } from '@tauri-apps/api/core';
import type { AppStatus, BackupEntry, CatalogItem, Relations, Hit, ListKey, SaveResult, SaveSlot, SaveView, Seg, TreeNode, WatchEvent } from './types';

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

type MockModule = typeof import('./mock');
let mockPromise: Promise<MockModule> | null = null;
function mock(): Promise<MockModule> {
  // DEV-only: in a production build this branch is dead code, so the mock is not shipped.
  if (!import.meta.env.DEV) return Promise.reject(new Error('Reeve must run inside its desktop window.'));
  mockPromise ??= import('./mock');
  return mockPromise;
}

async function call<T>(cmd: string, args?: Record<string, unknown>): Promise<T> {
  try {
    if (inTauri) return await tauriInvoke<T>(cmd, args);
    return (await (await mock()).handle(cmd, args ?? {})) as T;
  } catch (e) {
    throw new Error(typeof e === 'string' ? e : e instanceof Error ? e.message : String(e));
  }
}

export const api = {
  appStatus: () => call<AppStatus>('app_status'),
  itemCatalog: () => call<CatalogItem[]>('item_catalog'),
  listSaves: () => call<SaveSlot[]>('list_saves'),
  openSave: (path: string) => call<SaveView>('open_save', { path }),
  getView: () => call<SaveView | null>('get_view'),
  closeSave: () => call<null>('close_save'),
  reloadSave: () => call<SaveView>('reload_save'),
  setPlayerName: (player: number, name: string) => call<SaveView>('set_player_name', { player, name }),
  setStat: (player: number, key: string, value: number) => call<SaveView>('set_stat', { player, key, value }),
  setSkill: (player: number, code: string, field: 'level' | 'xp' | 'points', value: number) =>
    call<SaveView>('set_skill', { player, code, field, value }),
  setTalent: (player: number, code: string, slot: number, value: number) => call<SaveView>('set_talent', { player, code, slot, value }),
  setCoins: (player: number, coins: number) => call<SaveView>('set_coins', { player, coins }),
  editItem: (list: ListKey, index: number, edit: { count?: number; condition?: number; line?: string }) =>
    call<SaveView>('edit_item', { list, index, count: edit.count ?? null, condition: edit.condition ?? null, line: edit.line ?? null }),
  repairAll: (list: ListKey) => call<SaveView>('repair_all', { list }),
  clearStolen: (list: ListKey) => call<SaveView>('clear_stolen', { list }),
  addItem: (list: ListKey, id: string, count: number) => call<SaveView>('add_item', { list, id, count }),
  removeItem: (list: ListKey, index: number) => call<SaveView>('remove_item', { list, index }),
  relations: () => call<Relations>('relations'),
  setAffection: (npc: number, netId: string | null, value: number) => call<SaveView>('set_affection', { npc, netId, value }),
  setMood: (npc: number, value: number) => call<SaveView>('set_mood', { npc, value }),
  setReputation: (value: number) => call<SaveView>('set_reputation', { value }),
  setTechnology: (slot: number, value: number) => call<SaveView>('set_technology', { slot, value }),
  setTime: (field: 'year' | 'day' | 'hour' | 'minute', value: number) => call<SaveView>('set_time', { field, value }),
  setSetting: (key: string, value: number) => call<SaveView>('set_setting', { key, value }),
  treeChildren: (path: Seg[]) => call<TreeNode[]>('tree_children', { path }),
  treeSearch: (query: string) => call<Hit[]>('tree_search', { query }),
  setValue: (path: Seg[], text: string) => call<SaveView>('set_value', { path, text }),
  undo: () => call<SaveView>('undo'),
  redo: () => call<SaveView>('redo'),
  discard: () => call<SaveView>('discard'),
  save: () => call<SaveResult>('save'),
  listBackups: (path: string) => call<BackupEntry[]>('list_backups', { path }),
  restoreBackup: (backupPath: string) => call<SaveView>('restore_backup', { backupPath }),
  revealPath: (path: string) => call<null>('reveal_path', { path })
};

/** Subscribes to the backend's save-file watcher. Returns an unsubscribe function. */
export async function onWatch(fn: (e: WatchEvent) => void): Promise<() => void> {
  if (!inTauri) return () => {};
  const { listen } = await import('@tauri-apps/api/event');
  const offs = await Promise.all(['save-reloaded', 'save-conflict'].map((name) => listen<WatchEvent>(name, (e) => fn(e.payload))));
  return () => offs.forEach((off) => off());
}

// ---------- window chrome (no-ops outside Tauri) ----------
async function current() {
  const { getCurrentWindow } = await import('@tauri-apps/api/window');
  return getCurrentWindow();
}
export const win = {
  async minimize() {
    if (inTauri) await (await current()).minimize();
  },
  async toggleMaximize() {
    if (inTauri) await (await current()).toggleMaximize();
  },
  async close() {
    if (inTauri) await (await current()).close();
  }
};
