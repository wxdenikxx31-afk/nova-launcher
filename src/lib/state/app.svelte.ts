import { bridge } from '$lib/bridge';
import type {
  AppInfo, GameCopy, GameEdition, GamePhase, GameProgress, GameStatus, Links, NewsItem, Profile, Server, Settings,
} from '$lib/bridge';
import { cacheTheme, type Theme } from '$lib/theme/theme';

export type View = 'home' | 'news' | 'changelog' | 'mods' | 'profile' | 'settings' | 'auth';
export type ToastKind = 'info' | 'success' | 'error';

export interface Toast {
  id: number;
  kind: ToastKind;
  title: string;
  text?: string;
  action?: { label: string; run: () => void };
}

export interface Notice {
  id: number;
  icon: 'update' | 'news' | 'game' | 'security';
  title: string;
  text: string;
  at: number;
  read: boolean;
}

const DEFAULT_SETTINGS: Settings = {
  afterLaunch: 'minimize',
  autostart: false,
  autoUpdate: true,
  speedLimit: 0,
  motion: 'system',
  sounds: false,
  newsDigest: true,
  language: 'ru',
  favorites: [],
  winter: 'auto',
  telemetry: true,
};

const BUSY: GamePhase[] = ['checking', 'downloading', 'verifying', 'launching'];

class AppState {
  ready = $state(false);
  update = $state<{ version: string; busy: boolean } | null>(null);
  #update: { downloadAndInstall: () => Promise<void> } | null = null;
  info = $state<AppInfo>({ version: '', platform: '', runtime: bridge.runtime, engine: '' });
  links = $state<Links>({});

  view = $state<View>('home');
  article = $state<string | null>(null);
  authReturn = $state<'play' | View | null>(null);

  servers = $state<Server[]>([]);
  serversOk = $state(false);
  selectedId = $state(0);

  news = $state<NewsItem[]>([]);
  newsOk = $state(false);
  newsLoading = $state(false);

  signedIn = $state(false);
  login = $state('');
  profile = $state<Profile | null>(null);

  phase = $state<GamePhase>('idle');
  progress = $state<GameProgress | null>(null);
  speedTrail = $state<number[]>([]);
  paused = $state(false);
  status = $state<GameStatus | null>(null);
  sessionStarted = $state(0);

  settings = $state<Settings>({ ...DEFAULT_SETTINGS });

  serversOpen = $state(false);
  games = $state<GameCopy[]>([]);
  currentGame = $state('');
  noticesOpen = $state(false);
  queueFor = $state<Server | null>(null);

  toasts = $state<Toast[]>([]);
  notices = $state<Notice[]>([]);

  #seq = 0;
  #pollTimer = 0;
  #gameTimer = 0;
  #sawGame = false;
  #launchAt = 0;
  #goneTicks = 0;
  #stuckAt = 0;
  #stoppedAt = 0;
  #newsAt = Date.now();

  selected = $derived(this.servers.find((s) => s.id === this.selectedId) ?? null);
  online = $derived(this.servers.reduce((n, s) => n + s.online, 0));
  busy = $derived(BUSY.includes(this.phase));
  unread = $derived(this.notices.filter((n) => !n.read).length);
  windowHidden = $state(false);
  edition = $state<GameEdition | ''>('');
  winterOn = $derived(
    this.settings.winter === 'on' || (this.settings.winter === 'auto' && [11, 0, 1].includes(new Date().getMonth())),
  );
  snowLive = $derived(this.winterOn && !this.windowHidden);

  async boot() {
    this.#listen();
    const [info, links, settings, saved] = await Promise.all([
      bridge.app.info(),
      bridge.app.links(),
      bridge.settings.load(),
      bridge.servers.saved(),
    ]);
    this.info = info;
    this.links = links;
    this.settings = { ...DEFAULT_SETTINGS, ...settings };
    cacheTheme(this.settings.theme);
    this.selectedId = saved.id;

    await Promise.all([
      this.refreshServers(),
      this.refreshNews(),
      this.restoreSession(),
      this.refreshStatus(),
      this.refreshGames(),
    ]);

    if (!this.selected) {
      const best = this.servers.find((s) => s.recommended) ?? this.servers[0];
      if (best) this.selectedId = best.id;
    }

    this.#pollTimer = window.setInterval(() => {
      this.refreshServers();
      if (!this.windowHidden && Date.now() - this.#newsAt > 600_000) this.refreshNews();
    }, 20_000);
    this.#watchGame();
    this.#watchWindow();
    this.ready = true;

    this.notify('update', `Лаунчер обновлён до ${this.info.version}`, 'Новая заставка, а в «Модификациях» — Nova Help.');
    if (this.news[0]) this.notify('news', this.news[0].title, this.news[0].description);
    bridge.updater.check();
    this.checkUpdate();
  }

  async checkUpdate(manual = false) {
    if (bridge.runtime !== 'tauri') return;
    try {
      const { check } = await import('@tauri-apps/plugin-updater');
      const update = await check();
      if (!update) {
        if (manual) this.toast('success', 'У вас последняя версия', this.info.version);
        return;
      }
      this.#update = update;
      this.update = { version: update.version, busy: false };
      this.notify('update', `Доступна версия ${update.version}`, 'Нажмите «Обновить» сверху — лаунчер перезапустится сам.');
      if (manual) this.toast('info', `Доступна версия ${update.version}`, 'Кнопка «Обновить» — в верхней панели');
    } catch (e) {
      if (manual) this.toast('error', 'Не удалось проверить обновления', String(e));
    }
  }

  async installUpdate() {
    if (!this.#update || this.update?.busy) return;
    this.update = { ...this.update!, busy: true };
    try {
      await this.#update.downloadAndInstall();
      const { relaunch } = await import('@tauri-apps/plugin-process');
      await relaunch();
    } catch (e) {
      this.update = { ...this.update!, busy: false };
      this.toast('error', 'Не удалось обновиться', String(e));
    }
  }

  dispose() {
    clearInterval(this.#pollTimer);
    clearInterval(this.#gameTimer);
  }

  async #watchWindow() {
    const sync = async () => {
      let minimized = false;
      if (bridge.runtime === 'tauri') {
        const { getCurrentWindow } = await import('@tauri-apps/api/window');
        minimized = await getCurrentWindow().isMinimized().catch(() => false);
      }
      this.windowHidden = document.hidden || minimized;
    };
    document.addEventListener('visibilitychange', sync);
    if (bridge.runtime !== 'tauri') return;
    const { getCurrentWindow } = await import('@tauri-apps/api/window');
    const win = getCurrentWindow();
    win.onResized(sync);
    win.onFocusChanged(sync);
  }

  async #watchGame() {
    if (bridge.runtime !== 'tauri') return;
    const { invoke } = await import('@tauri-apps/api/core');
    const tick = async () => {
      const p = await invoke<{ game: boolean; boot: boolean; edition: GameEdition | '' }>('game_processes').catch(() => null);
      if (!p) return;
      if (p.game) this.#sawGame = true;
      if (p.edition && p.edition !== this.edition) {
        this.edition = p.edition;
        this.#writeSession();
      }
      const closing = Date.now() - this.#stoppedAt < 15_000;
      if ((this.phase === 'launching' || (this.phase === 'idle' && !closing)) && p.game) {
        this.phase = 'running';
        if (!this.sessionStarted) this.sessionStarted = Date.now();
      }
      if (this.phase === 'running' && !p.game) {
        const since = Date.now() - this.#launchAt;
        if (this.#sawGame ? ++this.#goneTicks >= 2 : (!p.boot && since > 120_000) || since > 600_000) {
          const opened = this.#sawGame;
          this.#endSession();
          if (!opened) this.toast('error', 'Игра не запустилась', 'RAGE:MP закрылся, а GTA V так и не открылась. Нажмите «Играть» ещё раз');
        }
      } else this.#goneTicks = 0;
      if (this.phase === 'launching' && !p.game && !p.boot) {
        this.#stuckAt ||= Date.now();
        if (Date.now() - this.#stuckAt > 90_000) {
          this.#stuckAt = 0;
          this.phase = 'idle';
          this.toast('error', 'Игра не запустилась', 'Нажмите «Играть» ещё раз');
          this.refreshStatus();
        }
      } else this.#stuckAt = 0;
    };
    await tick();
    this.#gameTimer = window.setInterval(tick, 3000);
  }

  #writeSession() {
    const s = this.selected;
    if (!s) return;
    bridge.session.write({
      server: { id: s.id, name: s.name, address: s.address },
      edition: this.edition,
      startedAt: this.sessionStarted || Date.now(),
      launcherVersion: this.info.version,
    });
  }

  #endSession() {
    this.edition = '';
    bridge.session.clear();
    const minutes = this.sessionStarted && this.#sawGame ? Math.max(1, Math.round((Date.now() - this.sessionStarted) / 60000)) : 0;
    this.phase = 'idle';
    this.sessionStarted = 0;
    this.#sawGame = false;
    this.#goneTicks = 0;
    this.progress = null;
    if (minutes) this.toast('info', 'Игра закрыта', `Вы провели в игре ${minutes} мин`);
    this.refreshStatus();
  }

  #listen() {
    bridge.on('game.phase', ({ phase }) => {
      this.phase = phase;
      if (phase !== 'downloading' && phase !== 'verifying') this.speedTrail = [];
      if (phase === 'idle') {
        this.progress = null;
        this.paused = false;
        this.refreshStatus();
      }
    });
    bridge.on('game.progress', (p) => {
      this.progress = p;
      if (p.speed > 0) this.speedTrail = [...this.speedTrail.slice(-47), p.speed];
    });
    bridge.on('game.launched', ({ server }) => {
      this.sessionStarted = Date.now();
      this.#launchAt = Date.now();
      this.#sawGame = false;
      this.#goneTicks = 0;
      this.#writeSession();
      this.toast('success', 'Игра запущена', server ? `Подключаемся к ${server}` : undefined);
      this.notify('game', 'Игра запущена', server ? `Сервер ${server}` : 'Приятной игры');
      if (this.settings.afterLaunch !== 'keep') bridge.app.minimize();
    });
    bridge.on('game.completed', ({ minutes }) => {
      this.sessionStarted = 0;
      this.toast('info', 'Сессия завершена', `Вы провели в игре ${minutes} мин`);
    });
    bridge.on('game.failed', ({ message, kind }) => {
      this.toast('error', kind === 'ragemp_missing' ? 'RAGE:MP не найден' : 'Не удалось запустить игру', message, {
        label: 'Настройки',
        run: () => this.go('settings'),
      });
    });
    bridge.on('updater.available', ({ version }) => {
      this.notify('update', `Доступна версия ${version}`, 'Обновление скачается в фоне и установится при перезапуске.');
    });
  }

  async refreshServers() {
    const res = await bridge.net.servers();
    this.serversOk = res.ok;
    if (res.ok) this.servers = res.list;
  }

  async refreshNews(manual = false) {
    if (this.newsLoading) return;
    this.newsLoading = true;
    this.#newsAt = Date.now();
    const res = await bridge.net.news().catch(() => null);
    this.newsLoading = false;
    this.newsOk = !!res?.ok;
    if (res?.ok) this.news = res.items;
    if (manual) {
      if (res?.ok) this.toast('success', 'Новости обновлены');
      else this.toast('error', 'Не удалось обновить новости', 'Показаны последние сохранённые');
    }
  }

  currentCopy = $derived(this.games.find((g) => g.path.toLowerCase() === this.currentGame.toLowerCase()) ?? null);

  async refreshGames() {
    if (bridge.runtime === 'tauri') {
      const { invoke } = await import('@tauri-apps/api/core');
      const scan = await invoke<{ current: string; games: GameCopy[] }>('rage_scan').catch(() => null);
      if (!scan) return;
      this.games = scan.games;
      this.currentGame = scan.current;
      if (!scan.current && scan.games.length) {
        await invoke('rage_select', { path: scan.games[0].path, platform: scan.games[0].platform }).catch(() => 0);
        this.currentGame = scan.games[0].path;
      }
    } else {
      this.games = [
        { path: String.raw`C:\Program Files\Rockstar Games\Grand Theft Auto V`, edition: 'legacy', platform: 'rockstar' },
        { path: String.raw`C:\Program Files (x86)\Steam\steamapps\common\Grand Theft Auto V Enhanced`, edition: 'enhanced', platform: 'steam' },
      ];
      this.currentGame ||= this.games[0].path;
    }
  }

  async pickGame(edition: GameEdition) {
    const name = edition === 'enhanced' ? 'Enhanced' : 'Legacy';
    if (bridge.runtime !== 'tauri') return;
    const { invoke } = await import('@tauri-apps/api/core');
    const res = await invoke<{ path: string; valid: boolean; canceled: boolean }>('game_pick_edition', { edition });
    if (res.canceled) return;
    if (!res.valid) {
      this.toast('error', 'Не та папка', edition === 'enhanced' ? 'В ней нет GTA5_Enhanced.exe' : 'В ней нет GTA5.exe');
      return;
    }
    this.toast('success', `Путь GTA V ${name} сохранён`, res.path);
    await this.refreshGames();
    const copy = this.games.find((g) => g.path.toLowerCase() === res.path.toLowerCase());
    if (copy && !this.currentCopy) await this.selectGame(copy);
  }

  async selectGame(g: GameCopy) {
    if (this.busy || this.phase === 'running') return;
    if (bridge.runtime === 'tauri') {
      const { invoke } = await import('@tauri-apps/api/core');
      try {
        await invoke('rage_select', { path: g.path, platform: g.platform });
      } catch (e) {
        this.toast('error', 'Не удалось сменить версию', String(e));
        return;
      }
    }
    this.currentGame = g.path;
    this.toast('success', g.edition === 'enhanced' ? 'GTA V Enhanced' : 'GTA V Legacy', 'Запуск пойдёт с этой версии');
  }

  async refreshStatus() {
    this.status = await bridge.game.status();
  }

  static readonly NOVA_ID_ENABLED = false;

  async restoreSession() {
    if (!AppState.NOVA_ID_ENABLED) return;
    const res = await bridge.auth.restore();
    if (!res.ok) return;
    this.signedIn = true;
    this.login = res.login;
    this.loadProfile();
  }

  async loadProfile() {
    this.profile = await bridge.auth.profile();
  }

  go(view: View) {
    this.article = null;
    this.serversOpen = false;
    this.noticesOpen = false;
    this.view = view;
  }

  toggleServers() {
    if (this.serversOpen) this.serversOpen = false;
    else this.openServers();
  }

  openServers() {
    if (this.view !== 'home' || this.article) this.go('home');
    this.serversOpen = true;
  }

  openArticle(slug: string) {
    this.article = slug;
  }

  async selectServer(id: number) {
    const s = this.servers.find((x) => x.id === id);
    if (!s) return;
    this.selectedId = id;
    await bridge.servers.save(s.id, s.address);
  }

  toggleFavorite(id: number) {
    const fav = this.settings.favorites;
    this.saveSettings({ favorites: fav.includes(id) ? fav.filter((x) => x !== id) : [...fav, id] });
  }

  async signedInAs(login: string) {
    this.signedIn = true;
    this.login = login;
    this.loadProfile();
    this.notify('security', 'Вход в NOVA ID', 'Новый вход с этого устройства. Если это были не вы — смените пароль.');
    const next = this.authReturn;
    this.authReturn = null;
    if (next === 'play') {
      this.go('home');
      this.play();
    } else {
      this.go(next ?? 'home');
    }
  }

  async signOut() {
    await bridge.auth.signOut();
    this.signedIn = false;
    this.login = '';
    this.profile = null;
    this.toast('info', 'Вы вышли из NOVA ID');
    if (this.view === 'profile') this.go('home');
  }

  authMode = $state<'login' | 'recover'>('login');

  requireAuth(ret: AppState['authReturn']) {
    this.authMode = 'login';
    this.authReturn = ret;
    this.go('auth');
  }

  openRecovery() {
    this.authMode = 'recover';
    this.authReturn = null;
    this.go('auth');
  }

  async play(force = false) {
    if (this.busy) return;
    if (this.phase === 'running') return;
    const server = this.selected;
    if (!server) {
      this.openServers();
      return;
    }
    if (server.queue > 0 && !force) {
      this.queueFor = server;
      return;
    }
    this.queueFor = null;
    this.phase = 'checking';
    if (bridge.runtime === 'tauri') {
      const { invoke } = await import('@tauri-apps/api/core');
      await invoke('game_clear_stale').catch(() => 0);
    }
    await bridge.game.play(server.id);
  }

  async switchAndPlay(id: number) {
    await this.selectServer(id);
    this.queueFor = null;
    this.play(true);
  }

  async stop() {
    if (this.phase === 'running' && bridge.runtime === 'tauri') {
      const { invoke } = await import('@tauri-apps/api/core');
      this.#stoppedAt = Date.now();
      await invoke('game_kill').catch(() => 0);
      await bridge.game.cancel();
      this.#endSession();
      return;
    }
    await bridge.game.cancel();
  }

  async togglePause() {
    this.paused = !this.paused;
    await bridge.game.pause(this.paused);
  }

  async repair() {
    if (this.busy) return;
    this.toast('info', 'Проверка файлов', 'Сверяем контрольные суммы и докачиваем только повреждённое');
    await bridge.game.repair();
  }

  #themeTimer = 0;

  setTheme(theme: Theme) {
    this.settings = { ...this.settings, theme };
    cacheTheme(theme);
    clearTimeout(this.#themeTimer);
    this.#themeTimer = window.setTimeout(() => bridge.settings.save($state.snapshot(this.settings)), 400);
  }

  async saveSettings(patch: Partial<Settings>) {
    this.settings = { ...this.settings, ...patch };
    await bridge.settings.save($state.snapshot(this.settings));
  }

  open(key: keyof Links) {
    const url = this.links[key];
    if (url) bridge.app.openExternal(url);
  }

  toast(kind: ToastKind, title: string, text?: string, action?: Toast['action']) {
    const id = ++this.#seq;
    this.toasts = [...this.toasts.slice(-2), { id, kind, title, text, action }];
    setTimeout(() => this.dismiss(id), kind === 'error' ? 7000 : 4200);
  }

  dismiss(id: number) {
    this.toasts = this.toasts.filter((t) => t.id !== id);
  }

  notify(icon: Notice['icon'], title: string, text: string) {
    this.notices = [{ id: ++this.#seq, icon, title, text, at: Date.now(), read: false }, ...this.notices].slice(0, 20);
  }

  markAllRead() {
    this.notices = this.notices.map((n) => ({ ...n, read: true }));
  }
}

export const app = new AppState();
