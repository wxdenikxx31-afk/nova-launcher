import { createDemoBridge } from './demo';
import { createEmitter } from './emitter';
import { browserSystemInfo } from './webinfo';
import type { AuthResult, Bridge, GamePhase, Server, Settings } from './types';

type Fn = (...args: unknown[]) => Promise<unknown>;
type Legacy = Record<string, Record<string, Fn>> & {
  on(channel: string, cb: (payload: unknown) => void): () => void;
};

const SETTINGS_KEY = 'nova.settings';

const asAuth = (raw: unknown): AuthResult => {
  const o = (raw ?? {}) as Record<string, unknown>;
  return {
    ok: !!o.ok,
    code: String(o.code ?? ''),
    message: String(o.message ?? ''),
    retryAfter: Number(o.retryAfter) || 0,
    login: String(o.login ?? ''),
  };
};

export function createElectronBridge(legacy: Legacy): Bridge {
  const own = createEmitter();
  const local = createDemoBridge();
  let servers: Server[] = [];
  let phase: GamePhase = 'idle';

  const setPhase = (next: GamePhase) => {
    phase = next;
    own.emit('game.phase', { phase: next });
  };

  async function play(serverId: number) {
    const server = servers.find((s) => s.id === serverId);
    await legacy.game.setServerId(serverId);
    if (server) await legacy.servers.save(server.id, server.address);
    setPhase('launching');
    const res = (await legacy.ragemp.launch(server?.address ?? '')) as { ok: boolean; code: string; message: string };
    if (res?.ok) {
      own.emit('game.launched', { server: server?.name ?? '' });
      setPhase('running');
      return;
    }
    setPhase('idle');
    own.emit('game.failed', {
      kind: res?.code === 'not_found' ? 'ragemp_missing' : 'spawn',
      message: res?.message || 'Не удалось запустить RAGE:MP',
    });
  }

  return {
    runtime: 'electron',
    app: {
      info: async () => {
        const i = (await legacy.app.info()) as { version?: string; platform?: string };
        return { version: i?.version ?? '', platform: i?.platform ?? '', runtime: 'electron', engine: 'Electron' };
      },
      links: async () => ((await legacy.app.links()) ?? {}) as Record<string, string>,
      minimize: async () => void (await legacy.app.minimize()),
      toggleMaximize: async () => {},
      close: async () => void (await legacy.app.close()),
      windowReady: async () => {},
      openExternal: async (url) => !!(await legacy.app.openExternal(url)),
    },
    mods: local.mods,
    session: { write: async () => false, clear: async () => {} },
    net: {
      launcherReleases: (page, perPage) => local.net.launcherReleases(page, perPage),
      async servers() {
        const r = (await legacy.net.servers()) as { ok: boolean; online: number; list?: Server[]; error?: string };
        servers = (r?.list ?? []).map((s, i) => ({
          ...s,
          tag: String(i + 1).padStart(2, '0'),
          address: (s as Server & { ip?: string }).ip ?? s.address ?? '',
        }));
        return { ok: !!r?.ok, online: r?.online ?? 0, list: servers, error: r?.error ?? '' };
      },
      async news() {
        const r = (await legacy.net.news()) as { ok: boolean; items: Record<string, string>[] };
        return {
          ok: !!r?.ok,
          items: (r?.items ?? []).map((n) => ({
            slug: n.slug, title: n.title, description: n.description, category: 'Новости',
            img: n.img, url: n.url, date: n.dateIso || n.date,
          })),
        };
      },
      async article(slug) {
        const a = (await legacy.net.article(slug)) as Record<string, unknown>;
        const text = String(a?.content ?? '');
        return {
          ok: !!a?.ok, slug, title: String(a?.title ?? ''), description: String(a?.lead ?? ''),
          category: String(a?.categoryName ?? ''), img: String(a?.img ?? ''), url: String(a?.url ?? ''),
          date: String(a?.dateIso || a?.date || ''), content: text, views: Number(a?.views) || 0,
          readMinutes: Math.max(1, Math.round(text.replace(/<[^>]+>/g, ' ').split(/\s+/).length / 180)),
        };
      },
      async changelog(page, perPage) {
        const r = (await legacy.net.changelog('newest', page, perPage)) as Record<string, unknown>;
        const items = ((r?.items as Record<string, unknown>[]) ?? []).map((x) => ({
          id: Number(x.id),
          version: String(x.slug ?? ''),
          title: String(x.summary ?? '').split('.')[0],
          summary: String(x.summary ?? ''),
          publishedAt: String(x.publishedAt ?? ''),
          entries: ((x.entries as Record<string, unknown>[]) ?? []).map((e) => ({
            id: Number(e.id), type: String(e.type) as 'added', content: String(e.content ?? ''),
          })),
        }));
        return {
          ok: !!r?.ok, items, currentPage: Number(r?.currentPage) || 1,
          lastPage: Number(r?.lastPage) || 1, total: Number(r?.total) || 0,
        };
      },
    },
    servers: {
      saved: async () => (await legacy.servers.saved()) as { id: number; address: string },
      save: async (id, address) => !!(await legacy.servers.save(id, address)),
    },
    auth: {
      state: async () => (await legacy.auth.state()) as { signedIn: boolean; awaitingCode: boolean; login: string },
      restore: async () => asAuth(await legacy.auth.restore()),
      beginSignIn: async (l, p) => asAuth(await legacy.auth.beginSignIn(l, p)),
      verifyCode: async (c, r) => asAuth(await legacy.auth.verifyCode(c, r)),
      beginRegistration: async () => ({ ok: false, code: 'unsupported', message: '', retryAfter: 0, login: '' }),
      verifyRegistration: async () => ({ ok: false, code: 'unsupported', message: '', retryAfter: 0, login: '' }),
      cancelSignIn: async () => void (await legacy.auth.cancelSignIn()),
      signOut: async () => void (await legacy.auth.signOut()),
      profile: async () => null,
      revokeSession: async () => false,
      beginRecovery: async () => ({ ok: false, code: 'unsupported', message: '', retryAfter: 0, login: '' }),
      finishRecovery: async () => ({ ok: false, code: 'unsupported', message: '', retryAfter: 0, login: '' }),
    },
    game: {
      async status() {
        const s = (await legacy.game.status()) as Record<string, unknown>;
        const rage = (await legacy.ragemp.detect()) as { ok: boolean; path: string };
        return {
          busy: !!s?.busy, installed: !!s?.installed, installDir: String(s?.installDir ?? ''),
          gamePath: String(s?.gamePath ?? ''), gamePathValid: !!s?.gamePathValid,
          ragempPath: rage?.ok ? rage.path : '', sizeOnDisk: 0, lastFailKind: String(s?.lastFailKind ?? ''),
        };
      },
      play,
      repair: async () => void (await legacy.game.repair()),
      cancel: async () => {
        await legacy.ragemp.cancel();
        if (phase !== 'idle') setPhase('idle');
      },
      pause: async () => {},
      detectGta: async () => String((await legacy.game.detectGta()) ?? ''),
      pickGta: async () => (await legacy.game.pickGta()) as { path: string; valid: boolean; canceled: boolean },
      async pickRagemp() {
        const r = (await legacy.ragemp.choosePath()) as { ok: boolean; code: string; path: string };
        return { path: r?.path ?? '', valid: !!r?.ok, canceled: r?.code === 'canceled' };
      },
    },
    updater: {
      check: async () => void (await legacy.updater.check()),
    },
    system: { info: browserSystemInfo },
    settings: {
      load: async () => JSON.parse(localStorage.getItem(SETTINGS_KEY) || '{}') as Partial<Settings>,
      save: async (s) => localStorage.setItem(SETTINGS_KEY, JSON.stringify(s)),
    },
    on(channel, cb) {
      const offOwn = own.on(channel, cb);
      const offLegacy = channel.startsWith('game.') || channel.startsWith('servers.')
        ? () => {}
        : legacy.on(channel, cb as (p: unknown) => void);
      return () => {
        offOwn();
        offLegacy();
      };
    },
  };
}
