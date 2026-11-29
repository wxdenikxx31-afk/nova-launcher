import content from '../demo/content.json';
import { createEmitter } from './emitter';
import { browserSystemInfo } from './webinfo';
import type {
  Article, AuthResult, Bridge, ChangelogRelease, GamePhase, NewsItem, Profile, Server, Settings,
} from './types';

const wait = (ms: number) => new Promise<void>((r) => setTimeout(r, ms));
const jitter = (ms: number) => ms * (0.75 + Math.random() * 0.5);

const GB = 1024 ** 3;
const MB = 1024 ** 2;
const RESOURCES_SIZE = 1.84 * GB;
const STORE_KEY = 'nova.demo';

interface DemoStore {
  installed: boolean;
  signedIn: boolean;
  login: string;
  saved: { id: number; address: string };
  settings: Partial<Settings>;
  revoked: string[];
}

function readStore(): DemoStore {
  const fallback: DemoStore = {
    installed: false,
    signedIn: false,
    login: '',
    saved: { id: 0, address: '' },
    settings: {},
    revoked: [],
  };
  try {
    return { ...fallback, ...JSON.parse(localStorage.getItem(STORE_KEY) || '{}') };
  } catch {
    return fallback;
  }
}

export function createDemoBridge(): Bridge {
  const events = createEmitter();
  const store = readStore();
  const persist = () => localStorage.setItem(STORE_KEY, JSON.stringify(store));

  let pending: { login: string; attempts: number } | null = null;
  let recovery = false;
  let run = 0;
  let paused = false;
  let phase: GamePhase = 'idle';

  const servers = content.servers as Server[];
  const drift = new Map<number, number>();

  function setPhase(next: GamePhase) {
    phase = next;
    events.emit('game.phase', { phase: next });
  }

  async function tick(id: number, ms: number) {
    const step = 50;
    for (let t = 0; t < ms; t += step) {
      if (id !== run) return false;
      await wait(step);
      while (paused && id === run) await wait(120);
    }
    return id === run;
  }

  async function download(id: number) {
    setPhase('downloading');
    const files = 412;
    let done = 0;
    let speed = 96 * MB;
    const names = ['client_resources/packages.rpf', 'dlcpacks/nova_vehicles.rpf', 'dlcpacks/nova_clothes.rpf',
      'client_resources/maps/mirage.ymap', 'client_resources/ui/hud.pak', 'dlcpacks/nova_interiors.rpf'];
    while (done < RESOURCES_SIZE) {
      if (!(await tick(id, 100))) return false;
      speed += (Math.random() - 0.45) * 12 * MB;
      speed = Math.min(168 * MB, Math.max(58 * MB, speed));
      done = Math.min(RESOURCES_SIZE, done + speed * 0.1);
      const ratio = done / RESOURCES_SIZE;
      events.emit('game.progress', {
        done,
        total: RESOURCES_SIZE,
        speed,
        file: names[Math.min(names.length - 1, Math.floor(ratio * names.length))],
        files: [Math.round(ratio * files), files],
      });
    }
    return true;
  }

  async function verify(id: number, total: number, label: string) {
    setPhase('verifying');
    for (let i = 0; i <= total; i += 7) {
      if (!(await tick(id, 40))) return false;
      events.emit('game.progress', { done: i, total, speed: 0, file: label, files: [i, total] });
    }
    return true;
  }

  async function play(serverId: number) {
    const id = ++run;
    paused = false;
    setPhase('checking');
    if (!(await tick(id, jitter(900)))) return;
    if (!store.installed) {
      if (!(await download(id))) return;
      if (!(await verify(id, 412, 'Проверка целостности'))) return;
      store.installed = true;
      persist();
    }
    setPhase('launching');
    if (!(await tick(id, 2200))) return;
    const server = servers.find((s) => s.id === serverId);
    events.emit('game.launched', { server: server?.name ?? '' });
    setPhase('running');
  }

  async function cancel() {
    const wasRunning = phase === 'running';
    run++;
    paused = false;
    if (wasRunning) events.emit('game.completed', { minutes: 42 });
    setPhase('idle');
  }

  async function repair() {
    const id = ++run;
    setPhase('checking');
    if (!(await tick(id, 600))) return;
    if (!(await verify(id, 2380, 'Сверка контрольных сумм'))) return;
    setPhase('idle');
  }

  function profile(): Profile {
    const p = content.profile as unknown as Omit<Profile, 'login'>;
    return {
      ...p,
      login: store.login,
      sessions: p.sessions.filter((s) => !store.revoked.includes(s.id)),
    };
  }

  const ok = (patch: Partial<AuthResult> = {}): AuthResult => ({
    ok: true, code: 'ok', message: '', retryAfter: 0, login: store.login, ...patch,
  });
  const fail = (code: string, message: string, retryAfter = 0): AuthResult => ({
    ok: false, code, message, retryAfter, login: '',
  });

  return {
    runtime: 'demo',
    app: {
      info: async () => ({ version: '4.0.0', platform: 'web', runtime: 'demo', engine: 'Браузер' }),
      links: async () => content.links,
      minimize: async () => {},
      toggleMaximize: async () => {},
      close: async () => {},
      openExternal: async (url) => {
        if (!/^https?:\/\//.test(url)) return false;
        window.open(url, '_blank', 'noopener');
        return true;
      },
    },
    net: {
      async servers() {
        await wait(jitter(260));
        const list = servers.map((s) => {
          const d = (drift.get(s.id) ?? 0) + Math.round((Math.random() - 0.5) * 24);
          drift.set(s.id, Math.max(-60, Math.min(60, d)));
          const online = Math.min(s.maxPlayers, s.online + d);
          const queue = s.queue ? Math.max(40, s.queue + Math.round(d / 2)) : 0;
          return { ...s, online, queue, ping: (s.ping ?? 20) + Math.round(Math.random() * 6) };
        });
        return { ok: true, online: list.reduce((n, s) => n + s.online, 0), list, error: '' };
      },
      async news() {
        await wait(jitter(380));
        return { ok: true, items: content.news.map(({ content: _, views: __, ...n }) => n) as NewsItem[] };
      },
      async article(slug) {
        await wait(jitter(220));
        const item = content.news.find((n) => n.slug === slug);
        if (!item) return { ok: false } as Article;
        const words = item.content.replace(/<[^>]+>/g, ' ').split(/\s+/).length;
        return { ...item, ok: true, readMinutes: Math.max(1, Math.round(words / 180)) } as Article;
      },
      async changelog(page, perPage) {
        await wait(jitter(300));
        const all = content.changelog as ChangelogRelease[];
        const lastPage = Math.max(1, Math.ceil(all.length / perPage));
        return {
          ok: true,
          items: all.slice((page - 1) * perPage, page * perPage),
          currentPage: page,
          lastPage,
          total: all.length,
        };
      },
    },
    servers: {
      saved: async () => store.saved,
      save: async (id, address) => {
        store.saved = { id, address };
        persist();
        return true;
      },
    },
    auth: {
      state: async () => ({ signedIn: store.signedIn, awaitingCode: !!pending, login: store.login }),
      async restore() {
        await wait(jitter(300));
        return store.signedIn ? ok() : fail('not_signed_in', '');
      },
      async beginSignIn(login, password) {
        await wait(jitter(750));
        if (!login.trim() || password.length < 6) {
          return fail('invalid_credentials', 'Неверный логин или пароль');
        }
        pending = { login: login.trim(), attempts: 0 };
        const name = login.includes('@') ? login.split('@')[0] : login;
        return ok({ code: 'code_sent', login: pending.login, maskedEmail: `${name.slice(0, 1)}•••••@gmail.com` });
      },
      async verifyCode(code) {
        await wait(jitter(650));
        if (!pending) return fail('expired_code', 'Код устарел, запросите новый');
        if (pending.attempts >= 4) return fail('rate_limited', 'Слишком много попыток', 30);
        if (code === '000000' || !/^\d{6}$/.test(code)) {
          pending.attempts++;
          return fail('invalid_code', 'Неверный код');
        }
        store.signedIn = true;
        store.login = pending.login;
        pending = null;
        persist();
        return ok();
      },
      cancelSignIn: async () => {
        pending = null;
      },
      signOut: async () => {
        store.signedIn = false;
        store.login = '';
        persist();
      },
      profile: async () => {
        await wait(jitter(420));
        return store.signedIn ? profile() : null;
      },
      revokeSession: async (id) => {
        await wait(jitter(400));
        store.revoked.push(id);
        persist();
        return true;
      },
      async beginRecovery(email) {
        await wait(jitter(700));
        if (!/^\S+@\S+\.\S+$/.test(email)) return fail('invalid_credentials', 'Проверьте адрес почты');
        recovery = true;
        return ok({ code: 'code_sent', maskedEmail: email.replace(/^(.).*(@.*)$/, '$1•••••$2') });
      },
      async finishRecovery(code, password) {
        await wait(jitter(700));
        if (!recovery) return fail('expired_code', 'Начните восстановление заново');
        if (code === '000000') return fail('invalid_code', 'Неверный код');
        if (password.length < 8) return fail('invalid_credentials', 'Пароль слишком короткий');
        recovery = false;
        return ok();
      },
    },
    game: {
      status: async () => ({
        busy: phase !== 'idle' && phase !== 'running',
        installed: store.installed,
        installDir: 'C:\\Games\\NOVA',
        gamePath: 'C:\\Program Files\\Rockstar Games\\Grand Theft Auto V',
        gamePathValid: true,
        ragempPath: 'C:\\RAGEMP',
        sizeOnDisk: store.installed ? RESOURCES_SIZE : 0,
        lastFailKind: '',
      }),
      play: async (id) => void play(id),
      repair: async () => void repair(),
      cancel,
      pause: async (value) => {
        paused = value;
      },
      detectGta: async () => 'C:\\Program Files\\Rockstar Games\\Grand Theft Auto V',
      pickGta: async () => ({ path: 'D:\\Games\\Grand Theft Auto V', valid: true, canceled: false }),
      pickRagemp: async () => ({ path: 'D:\\RAGEMP', valid: true, canceled: false }),
    },
    updater: {
      check: async () => {
        await wait(900);
        events.emit('updater.none', {});
      },
    },
    system: { info: browserSystemInfo },
    settings: {
      load: async () => store.settings,
      save: async (s) => {
        store.settings = s;
        persist();
      },
    },
    on: events.on,
  };
}
