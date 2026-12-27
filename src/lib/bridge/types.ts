export type Runtime = 'tauri' | 'electron' | 'demo';

export interface AppInfo {
  version: string;
  platform: string;
  runtime: Runtime;
  engine: string;
}

export type Links = Partial<Record<
  'site' | 'shop' | 'forum' | 'support' | 'discord' | 'youtube' | 'vk' | 'telegram' | 'register' | 'recover' | 'rules',
  string
>>;

export interface Server {
  id: number;
  name: string;
  tag: string;
  online: number;
  maxPlayers: number;
  queue: number;
  multiplier: number;
  address: string;
  isOnline: boolean;
  isNew?: boolean;
  recommended?: boolean;
  ping?: number;
  tags?: string[];
  logo?: string;
}

export type FeedSource = 'remote' | 'cache' | 'demo' | 'none';

export interface ServersResult {
  ok: boolean;
  online: number;
  list: Server[];
  error: string;
  source?: FeedSource;
}

export interface NewsItem {
  slug: string;
  title: string;
  description: string;
  category: string;
  img: string;
  url: string;
  date: string;
  pinned?: boolean;
  endsAt?: string;
}

export interface Article extends NewsItem {
  ok: boolean;
  content: string;
  views: number;
  readMinutes: number;
}

export type ChangeKind = 'added' | 'fixed' | 'changed';
export type PatchScale = 'major' | 'patch' | 'hotfix';
export type BulletKind = 'new' | 'fix' | 'balance' | 'change';
export type SectionIcon =
  | 'shirt' | 'car' | 'shield' | 'crosshair' | 'snowflake' | 'gift'
  | 'trophy' | 'monitor' | 'wrench' | 'coins' | 'paw' | 'map'
  | 'phone' | 'award' | 'briefcase' | 'home' | 'fuel' | 'sparkles'
  | 'backpack' | 'flame' | 'megaphone' | 'lock' | 'heart' | 'compass';

export interface ChangelogBullet {
  id: number;
  kind: BulletKind;
  subject?: string;
  text: string;
}

export interface ChangelogSection {
  id: string;
  title: string;
  icon: SectionIcon;
  items: ChangelogBullet[];
}

export interface ChangelogRelease {
  id: number;
  version: string;
  title: string;
  summary: string;
  publishedAt: string;
  scale?: PatchScale;
  highlights?: string[];
  sections?: ChangelogSection[];
  entries: { id: number; type: ChangeKind; content: string }[];
  server?: string;
}

export interface ChangelogPage {
  ok: boolean;
  items: ChangelogRelease[];
  currentPage: number;
  lastPage: number;
  total: number;
  source?: FeedSource;
}

export interface Mod {
  id: string;
  title: string;
  description: string;
  category: string;
  version: string;
  author: string;
  size: number;
  url: string;
  sha256: string;
  preview?: string;
  features?: string[];
  installed: boolean;
  installedVersion: string | null;
  verified: boolean;
}

export interface ModsResult {
  ok: boolean;
  items: Mod[];
  source: FeedSource;
}

export interface ModAction {
  ok: boolean;
  message: string;
  mods?: ModsResult;
}

export interface SessionContext {
  server: { id: number; name: string; address: string };
  edition: GameEdition | '';
  startedAt: number;
  launcherVersion: string;
}

export type GameEdition = 'legacy' | 'enhanced';

export interface GameCopy {
  path: string;
  edition: GameEdition;
  platform: 'steam' | 'epic' | 'rockstar';
}

export type AuthCode =
  | 'ok'
  | 'code_sent'
  | 'invalid_credentials'
  | 'invalid_code'
  | 'expired_code'
  | 'rate_limited'
  | 'network'
  | 'not_signed_in';

export interface AuthResult {
  ok: boolean;
  code: AuthCode | string;
  message: string;
  retryAfter: number;
  login: string;
  maskedEmail?: string;
  twoFactorMethod?: string;
}

export interface AuthState {
  signedIn: boolean;
  awaitingCode: boolean;
  login: string;
}

export interface Character {
  id: number;
  name: string;
  server: string;
  level: number;
  hours: number;
  faction: string;
  job: string;
  cash: number;
  bank: number;
  lastSeen: string;
  property: number;
  vehicles: number;
}

export interface Session {
  id: string;
  device: string;
  location: string;
  lastActive: string;
  current?: boolean;
}

export interface Vehicle {
  id: number;
  title: string;
  model: string;
  plate: string;
  kind: string;
  fuel: number;
  insured: boolean;
  locked: boolean;
  location: string;
  owner: string;
  character: string;
  server: string;
}

export interface Profile {
  login: string;
  novaId: string;
  email: string;
  createdAt: string;
  status: 'player' | 'vip' | 'premium';
  vipUntil?: string;
  coins: number;
  hoursTotal: number;
  twoFactor: boolean;
  characters: Character[];
  vehicles?: Vehicle[];
  sessions: Session[];
  activity: number[];
  achievements: { id: string; title: string; hint: string; done: boolean; progress?: number }[];
}

export interface GameStatus {
  busy: boolean;
  installed: boolean;
  installDir: string;
  gamePath: string;
  gamePathValid: boolean;
  ragempPath: string;
  sizeOnDisk: number;
  lastFailKind: string;
}

export type GamePhase = 'idle' | 'auth' | 'checking' | 'downloading' | 'verifying' | 'launching' | 'running';

export interface GameProgress {
  done: number;
  total: number;
  speed: number;
  file: string;
  files: [number, number];
}

export interface PickResult {
  path: string;
  valid: boolean;
  canceled: boolean;
}

export interface SystemInfo {
  os: string;
  cpu: string;
  cores: number;
  ramTotal: number;
  ramFree: number;
  gpu: string;
  diskFree: number;
  diskTotal: number;
  diskMount: string;
  uptime: number;
}

export interface Settings {
  afterLaunch: 'minimize' | 'tray' | 'keep';
  autostart: boolean;
  autoUpdate: boolean;
  speedLimit: number;
  motion: 'system' | 'full' | 'reduced';
  sounds: boolean;
  newsDigest: boolean;
  language: 'ru' | 'en';
  favorites: number[];
  winter: 'auto' | 'on' | 'off';
  telemetry: boolean;
  theme?: import('$lib/theme/theme').Theme;
}

export interface EventMap {
  'game.phase': { phase: GamePhase };
  'game.progress': GameProgress;
  'game.failed': { kind: string; message: string };
  'game.launched': { server: string };
  'game.completed': { minutes: number };
  'updater.available': { version: string; size: number };
  'updater.none': Record<string, never>;
  'updater.progress': { done: number; total: number };
  'updater.readyToInstall': { version: string };
  'servers.updated': ServersResult;
  'app:url-launch': string;
}

export type Channel = keyof EventMap;

export interface Bridge {
  runtime: Runtime;
  app: {
    info(): Promise<AppInfo>;
    links(): Promise<Links>;
    minimize(): Promise<void>;
    toggleMaximize(): Promise<void>;
    close(): Promise<void>;
    openExternal(url: string): Promise<boolean>;
    windowReady(): Promise<void>;
  };
  net: {
    servers(): Promise<ServersResult>;
    news(): Promise<{ ok: boolean; items: NewsItem[]; source?: FeedSource }>;
    article(slug: string): Promise<Article>;
    changelog(page: number, perPage: number, server?: string): Promise<ChangelogPage>;
    launcherReleases(page: number, perPage: number): Promise<ChangelogPage>;
  };
  mods: {
    list(): Promise<ModsResult>;
    install(id: string): Promise<ModAction>;
    remove(id: string): Promise<ModAction>;
  };
  session: {
    write(context: SessionContext): Promise<boolean>;
    clear(): Promise<void>;
  };
  servers: {
    saved(): Promise<{ id: number; address: string }>;
    save(id: number, address: string): Promise<boolean>;
  };
  auth: {
    state(): Promise<AuthState>;
    restore(): Promise<AuthResult>;
    beginSignIn(login: string, password: string): Promise<AuthResult>;
    verifyCode(code: string, remember: boolean): Promise<AuthResult>;
    beginRegistration(login: string, email: string, password: string): Promise<AuthResult>;
    verifyRegistration(code: string, remember: boolean): Promise<AuthResult>;
    cancelSignIn(): Promise<void>;
    signOut(): Promise<void>;
    profile(): Promise<Profile | null>;
    revokeSession(id: string): Promise<boolean>;
    beginRecovery(email: string): Promise<AuthResult>;
    finishRecovery(code: string, password: string): Promise<AuthResult>;
  };
  game: {
    status(): Promise<GameStatus>;
    play(serverId: number): Promise<void>;
    repair(): Promise<void>;
    cancel(): Promise<void>;
    pause(paused: boolean): Promise<void>;
    detectGta(): Promise<string>;
    pickGta(): Promise<PickResult>;
    pickRagemp(): Promise<PickResult>;
  };
  updater: {
    check(): Promise<void>;
  };
  system: {
    info(): Promise<SystemInfo>;
  };
  settings: {
    load(): Promise<Partial<Settings>>;
    save(settings: Settings): Promise<void>;
  };
  on<C extends Channel>(channel: C, cb: (payload: EventMap[C]) => void): () => void;
}
