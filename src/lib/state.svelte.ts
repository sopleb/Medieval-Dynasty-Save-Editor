// Central application state. Every command result flows through here.

import { api, onWatch } from './api/client';
import type { AppStatus, BackupEntry, CatalogItem, SaveSlot, SaveView, WatchEvent } from './api/types';

export type PageId = 'saves' | 'character' | 'skills' | 'inventory' | 'village' | 'people' | 'storage' | 'rules' | 'values' | 'save';
export type Group = 'WORLD' | 'PLAYER' | 'VILLAGE' | 'DATA' | 'WRITE';

export interface PageDef {
  id: PageId;
  n: string;
  title: string;
  group: Group;
}

export const GROUPS: Group[] = ['WORLD', 'PLAYER', 'VILLAGE', 'DATA', 'WRITE'];

export const PAGES: PageDef[] = [
  { id: 'saves', n: '01', title: 'Saves', group: 'WORLD' },
  { id: 'character', n: '02', title: 'Character', group: 'PLAYER' },
  { id: 'skills', n: '03', title: 'Skills', group: 'PLAYER' },
  { id: 'inventory', n: '04', title: 'Inventory', group: 'PLAYER' },
  { id: 'village', n: '05', title: 'Village', group: 'VILLAGE' },
  { id: 'people', n: '06', title: 'Relationships', group: 'VILLAGE' },
  { id: 'storage', n: '07', title: 'Storage', group: 'VILLAGE' },
  { id: 'rules', n: '08', title: 'World rules', group: 'VILLAGE' },
  { id: 'values', n: '09', title: 'All values', group: 'DATA' },
  { id: 'save', n: '10', title: 'Save & backups', group: 'WRITE' }
];

export interface Toast {
  id: number;
  kind: 'error' | 'ok' | 'info';
  text: string;
}

let toastSeq = 0;

class AppState {
  status = $state<AppStatus | null>(null);
  saves = $state.raw<SaveSlot[]>([]);
  /** Every item the game defines (bundled table). */
  catalog = $state.raw<CatalogItem[]>([]);
  catalogById = $derived(new Map(this.catalog.map((c) => [c.id, c])));
  savesLoaded = $state(false);
  savesError = $state<string | null>(null);
  view = $state.raw<SaveView | null>(null);
  page = $state<PageId>('saves');
  /** Selected player (index into view.players). */
  player = $state(0);
  busy = $state(0);
  toasts = $state<Toast[]>([]);
  backups = $state.raw<BackupEntry[]>([]);
  switcherOpen = $state(false);
  /** Bumps whenever the tree may have changed, so the All values page reloads what it shows. */
  epoch = $state(0);

  pending = $derived(this.view?.changes.length ?? 0);
  current = $derived(this.view?.players[Math.min(this.player, (this.view?.players.length ?? 1) - 1)] ?? null);

  async boot() {
    try {
      [this.status, this.catalog] = await Promise.all([api.appStatus(), api.itemCatalog()]);
    } catch (e) {
      this.toast(msg(e));
    }
    await this.refreshSaves();
    void onWatch((e) => this.onWatch(e));
    try {
      // the backend may already have a save open (after a webview reload)
      const v = await api.getView();
      if (v) {
        this.view = v;
        this.page = 'character';
      }
    } catch {
      /* no save open */
    }
  }

  closeAfterSave = $state(readFlag('reeve.closeAfterSave'));

  setCloseAfterSave(on: boolean) {
    this.closeAfterSave = on;
    writeFlag('reeve.closeAfterSave', on);
  }

  private onWatch(e: WatchEvent) {
    if (!this.view) return;
    if (e.kind === 'reloaded') {
      if (e.view.path !== this.view.path) return;
      this.view = e.view;
      this.epoch++;
      this.toast('Medieval Dynasty saved this world. Reloaded the new version.', 'ok');
      this.loadBackups();
      this.refreshSaves();
    } else if (e.path === this.view.path) {
      this.view = { ...this.view, diskChanged: true };
    }
  }

  async reloadFromDisk() {
    if (await this.edit(api.reloadSave)) {
      this.toast('Reloaded from disk.', 'ok');
      this.loadBackups();
    }
  }

  async pollStatus() {
    try {
      this.status = await api.appStatus();
    } catch {
      /* transient */
    }
  }

  async refreshSaves() {
    try {
      this.saves = await api.listSaves();
      this.savesError = null;
    } catch (e) {
      this.savesError = msg(e);
    } finally {
      this.savesLoaded = true;
    }
  }

  go(p: PageId) {
    this.page = p;
    this.switcherOpen = false;
  }

  toast(text: string, kind: Toast['kind'] = 'error') {
    const t = { id: ++toastSeq, kind, text };
    this.toasts = [...this.toasts, t].slice(-4);
    setTimeout(() => this.dismiss(t.id), kind === 'error' ? 7000 : 3500);
  }

  dismiss(id: number) {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }

  /** Runs a command that returns a fresh view. Errors become toasts; returns success. */
  async edit(fn: () => Promise<SaveView>): Promise<boolean> {
    this.busy++;
    try {
      this.view = await fn();
      this.epoch++;
      return true;
    } catch (e) {
      this.toast(msg(e));
      return false;
    } finally {
      this.busy--;
    }
  }

  async open(path: string) {
    const ok = await this.edit(() => api.openSave(path));
    if (ok) {
      this.player = 0;
      if (this.page === 'saves') this.page = 'character';
      this.loadBackups();
      this.refreshSaves();
    }
    return ok;
  }

  async close() {
    try {
      await api.closeSave();
    } catch (e) {
      this.toast(msg(e));
    }
    this.view = null;
    this.backups = [];
    this.page = 'saves';
  }

  async loadBackups() {
    if (!this.view) return;
    try {
      this.backups = await api.listBackups(this.view.path);
    } catch (e) {
      this.toast(msg(e));
    }
  }

  undo() {
    if (this.view?.canUndo) return this.edit(api.undo);
  }
  redo() {
    if (this.view?.canRedo) return this.edit(api.redo);
  }
  discard() {
    if (this.pending) return this.edit(api.discard);
  }

  async save() {
    if (!this.view || !this.pending) return;
    this.busy++;
    try {
      await api.save();
      const file = this.view.file;
      if (this.closeAfterSave) {
        await this.close();
        this.toast(`Saved ${file} and closed it. Backup written first.`, 'ok');
        this.refreshSaves();
        return;
      }
      this.view = await api.getView();
      this.epoch++;
      this.toast(
        this.status?.gameRunning
          ? `Saved ${file} · backup written first. Load it from the game's menu to see the changes.`
          : `Saved ${file} · backup written first.`,
        'ok'
      );
      this.loadBackups();
      this.refreshSaves();
    } catch (e) {
      this.toast(msg(e));
    } finally {
      this.busy--;
    }
  }
}

function readFlag(key: string): boolean {
  try {
    return localStorage.getItem(key) === '1';
  } catch {
    return false;
  }
}

function writeFlag(key: string, on: boolean) {
  try {
    localStorage.setItem(key, on ? '1' : '0');
  } catch {
    /* storage unavailable: the setting lasts for this session only */
  }
}

export function msg(e: unknown): string {
  if (typeof e === 'string') return e;
  if (e instanceof Error) return e.message;
  return String(e);
}

export const app = new AppState();
