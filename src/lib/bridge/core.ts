import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { createElectronBridge } from './electron';
import { createEmitter } from './emitter';
import type { Bridge } from './types';

type Fn = (...args: unknown[]) => Promise<unknown>;

const call = (ch: string) => (...args: unknown[]) => invoke('core_call', { ch, args });

function legacyShim(base: Bridge) {
  const handlers = new Map<string, Set<(p: unknown) => void>>();
  listen<{ channel: string; payload: unknown }>('core-event', (e) => {
    handlers.get(e.payload.channel)?.forEach((cb) => cb(e.payload.payload));
  });
  const group = (prefix: string, names: string[]) =>
    Object.fromEntries(names.map((n) => [n, call(`${prefix}:${n}`)])) as Record<string, Fn>;

  return {
    app: {
      info: call('app:info'),
      links: call('app:links'),
      minimize: () => base.app.minimize(),
      close: () => base.app.close(),
      openExternal: (url: unknown) => base.app.openExternal(String(url)),
    },
    servers: group('servers', ['saved', 'save']),
    net: group('net', ['servers', 'news', 'changelog', 'article']),
    auth: group('auth', ['state', 'restore', 'beginSignIn', 'verifyCode', 'cancelSignIn', 'signOut']),
    updater: group('updater', ['check', 'state']),
    game: {
      ...group('game', ['status', 'play', 'repair', 'launchOffline', 'cancel', 'detectGta', 'setGamePath', 'setServerId']),
      async pickGta() {
        const path = await invoke<string | null>('core_pick_dir', { title: 'Выберите папку с GTA V' });
        if (!path) return { path: '', valid: false, canceled: true };
        const valid = !!(await invoke('core_call', { ch: 'game:isValidGtaDir', args: [path] }));
        if (valid) await invoke('core_call', { ch: 'game:setGamePath', args: [path] });
        return { path, valid, canceled: false };
      },
    },
    ragemp: {
      ...group('ragemp', ['launch', 'download', 'cancel', 'runInstaller', 'detect']),
      async choosePath() {
        const path = await invoke<string | null>('core_pick_dir', { title: 'Выберите папку RAGE Multiplayer' });
        if (!path) return { ok: false, code: 'canceled', message: '', path: '' };
        return invoke('core_call', { ch: 'ragemp:setPath', args: [path] });
      },
    },
    on(channel: string, cb: (p: unknown) => void) {
      if (!handlers.has(channel)) handlers.set(channel, new Set());
      handlers.get(channel)!.add(cb);
      return () => handlers.get(channel)?.delete(cb);
    },
  };
}

export function withCore(base: Bridge): Bridge {
  const ownEvents = createEmitter();
  const status = invoke<{ running: boolean; dir: string }>('core_status').catch(() => ({ running: false, dir: '' }));
  const real = status.then((s) => {
    if (!s.running) return null;
    const b = createElectronBridge(legacyShim(base) as never);
    return {
      ...b,
      runtime: 'tauri',
      app: {
        ...b.app,
        info: async () => {
          const core = await b.app.info();
          return { ...(await base.app.info()), runtime: 'tauri' as const, engine: `Ядро NOVA ${core.version} · ${s.dir}` };
        },
        minimize: base.app.minimize,
        toggleMaximize: base.app.toggleMaximize,
        close: base.app.close,
        openExternal: base.app.openExternal,
      },
      auth: base.auth,
      mods: base.mods,
      session: base.session,
      net: {
        ...b.net,
        changelog: async (page, perPage, server) => {
          const own = await base.net.changelog(page, perPage, server).catch(() => null);
          return own?.ok && own.items.length ? own : b.net.changelog(page, perPage);
        },
        launcherReleases: base.net.launcherReleases,
      },
      system: base.system,
      settings: base.settings,
    } satisfies Bridge;
  });

  const pick = async () => (await real) ?? base;
  const servers = new Map<number, string>();

  const ownGame = {
    ...base.game,
    async status() {
      const s = await base.game.status();
      const scan = await invoke<{ rage: string; current: string }>('rage_scan');
      return { ...s, ragempPath: scan.rage, gamePath: scan.current, gamePathValid: !!scan.current, installed: true };
    },
    async play(serverId: number) {
      const address = servers.get(serverId) ?? '';
      ownEvents.emit('game.phase', { phase: 'launching' });
      try {
        await invoke('rage_launch', { address });
        ownEvents.emit('game.launched', { server: address });
        ownEvents.emit('game.phase', { phase: 'running' });
      } catch (e) {
        ownEvents.emit('game.phase', { phase: 'idle' });
        ownEvents.emit('game.failed', { kind: 'ragemp_missing', message: String(e) });
      }
    },
    async cancel() {
      ownEvents.emit('game.phase', { phase: 'idle' });
    },
  };
  const wrap = <G extends keyof Bridge>(g: G) =>
    new Proxy({} as Bridge[G] & object, {
      get: (_, name: string) => async (...args: unknown[]) => {
        const b = await pick();
        if (g === 'net' && name === 'launcherReleases') return base.net.launcherReleases(...(args as [number, number]));
        const target = (g === 'game' && b === base ? ownGame : b[g]) as unknown as Record<string, Fn>;
        const r = await target[name](...args);
        if (g === 'net' && name === 'servers') for (const sv of (r as { list?: { id: number; address: string }[] }).list ?? []) servers.set(sv.id, sv.address);
        return r;
      },
    });

  return {
    runtime: 'tauri',
    app: wrap('app'),
    net: wrap('net'),
    servers: wrap('servers'),
    auth: wrap('auth'),
    mods: base.mods,
    session: base.session,
    game: wrap('game'),
    updater: wrap('updater'),
    system: base.system,
    settings: base.settings,
    on(channel, cb) {
      const offOwn = ownEvents.on(channel, cb);
      let off: () => void = () => {};
      let dead = false;
      pick().then((b) => {
        if (!dead) off = b.on(channel, cb);
      });
      return () => {
        dead = true;
        off();
        offOwn();
      };
    },
  };
}
