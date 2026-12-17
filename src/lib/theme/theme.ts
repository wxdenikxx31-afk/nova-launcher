
export type TokenKey =
  | 'bg'
  | 'bgDeep'
  | 'panel'
  | 'raised'
  | 'raised2'
  | 'fg'
  | 'fg2'
  | 'fg3'
  | 'nova'
  | 'novaHi'
  | 'novaInk'
  | 'ok'
  | 'warn'
  | 'bad';

export interface Theme {
  accent: string;
  bg: string;
  text: string;
  ok: string;
  warn: string;
  bad: string;
  overrides: Partial<Record<TokenKey, string>>;
  depth: number;
  glow: number;
  logoAccent: boolean;
  radius: number;
}

export interface ThemePreset {
  id: string;
  name: string;
  theme: Theme;
}

export const DEFAULT_THEME: Theme = {
  accent: '#ffc300',
  bg: '#0d0d0e',
  text: '#ececec',
  ok: '#4cc38a',
  warn: '#e5a23a',
  bad: '#e5484d',
  overrides: {},
  depth: 1,
  glow: 1,
  logoAccent: false,
  radius: 2,
};

const preset = (id: string, name: string, t: Partial<Theme>): ThemePreset => ({
  id,
  name,
  theme: { ...DEFAULT_THEME, ...t, overrides: { ...(t.overrides ?? {}) } },
});

export const PRESETS: ThemePreset[] = [
  preset('nova', 'NOVA', {}),
  preset('oled', 'OLED', { bg: '#000000', depth: 1.25 }),
  preset('ice', 'Лёд', { accent: '#5ac8fa', bg: '#0a0d12', text: '#e8eef5', logoAccent: true }),
  preset('mint', 'Мята', { accent: '#3ddc97', bg: '#0a0f0d', text: '#e6f0eb', logoAccent: true }),
  preset('violet', 'Фиолет', { accent: '#a78bfa', bg: '#0e0c14', text: '#ece9f5', logoAccent: true }),
  preset('sakura', 'Сакура', { accent: '#ff7eb6', bg: '#120c10', text: '#f5e9ef', logoAccent: true }),
  preset('sunset', 'Закат', { accent: '#ff7a45', bg: '#120d0b', text: '#f3ebe6', logoAccent: true }),
  preset('blood', 'Кровь', { accent: '#ef4444', bg: '#0f0a0a', text: '#f0e6e6', bad: '#ff8a65', logoAccent: true }),
  preset('lime', 'Лайм', { accent: '#b4f03c', bg: '#0c0e09', text: '#eaf0e2', logoAccent: true }),
  preset('gold', 'Золото', { accent: '#e8b86b', bg: '#100e0b', text: '#efe9df', glow: 0.7, radius: 6, logoAccent: true }),
  preset('mono', 'Монохром', { accent: '#e5e5e5', bg: '#0b0b0b', text: '#f2f2f2', glow: 0.5, logoAccent: true }),
  preset('paper', 'Бумага', {
    accent: '#d99a00',
    bg: '#f1efe9',
    text: '#1c1b18',
    ok: '#1f9d63',
    warn: '#b8730f',
    bad: '#c9363b',
    depth: 1.4,
  }),
];

export const TOKEN_LABELS: Record<TokenKey, string> = {
  bg: 'Фон окна',
  bgDeep: 'Глубокий фон',
  panel: 'Панели',
  raised: 'Карточки',
  raised2: 'Карточки при наведении',
  fg: 'Основной текст',
  fg2: 'Второстепенный текст',
  fg3: 'Подписи',
  nova: 'Акцент',
  novaHi: 'Акцент при наведении',
  novaInk: 'Текст на акценте',
  ok: 'Успех',
  warn: 'Предупреждение',
  bad: 'Ошибка',
};

type RGB = [number, number, number];

const clamp = (n: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, n));

export function parseHex(hex: string): RGB | null {
  const m = /^#?([0-9a-f]{3}|[0-9a-f]{6})$/i.exec(hex.trim());
  if (!m) return null;
  let h = m[1];
  if (h.length === 3) h = h.replace(/./g, (c) => c + c);
  const n = parseInt(h, 16);
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export const isHex = (s: string) => parseHex(s) !== null;

export function toHex([r, g, b]: RGB): string {
  return '#' + [r, g, b].map((v) => Math.round(clamp(v, 0, 255)).toString(16).padStart(2, '0')).join('');
}

function rgbOf(hex: string, fallback: string): RGB {
  return parseHex(hex) ?? parseHex(fallback)!;
}

export function mix(a: string, b: string, t: number): string {
  const x = rgbOf(a, '#000');
  const y = rgbOf(b, '#000');
  return toHex([x[0] + (y[0] - x[0]) * t, x[1] + (y[1] - x[1]) * t, x[2] + (y[2] - x[2]) * t]);
}

export function luminance(hex: string): number {
  const [r, g, b] = rgbOf(hex, '#000').map((v) => {
    const c = v / 255;
    return c <= 0.03928 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a: string, b: string): number {
  const la = luminance(a);
  const lb = luminance(b);
  return (Math.max(la, lb) + 0.05) / (Math.min(la, lb) + 0.05);
}

export const isLight = (hex: string) => luminance(hex) > 0.35;

const triple = (hex: string) => rgbOf(hex, '#000').join(' ');

export function deriveTokens(t: Theme): Record<TokenKey, string> {
  const bg = toHex(rgbOf(t.bg, DEFAULT_THEME.bg));
  const fg = toHex(rgbOf(t.text, DEFAULT_THEME.text));
  const accent = toHex(rgbOf(t.accent, DEFAULT_THEME.accent));
  const light = isLight(bg);
  const d = clamp(t.depth, 0.3, 3);

  const tokens: Record<TokenKey, string> = {
    bg,
    bgDeep: light ? mix(bg, fg, 0.04 * d) : mix(bg, '#000000', 0.3 * d),
    panel: light ? mix(bg, '#ffffff', 0.5) : mix(bg, fg, 0.025 * d),
    raised: mix(bg, fg, (light ? 0.05 : 0.063) * d),
    raised2: mix(bg, fg, (light ? 0.085 : 0.099) * d),
    fg,
    fg2: mix(fg, bg, 0.327),
    fg3: mix(fg, bg, 0.525),
    nova: accent,
    novaHi: light ? mix(accent, '#000000', 0.12) : mix(accent, '#ffffff', 0.2),
    novaInk: contrast(accent, '#141000') >= contrast(accent, '#ffffff') ? mix(accent, '#000000', 0.92) : '#ffffff',
    ok: toHex(rgbOf(t.ok, DEFAULT_THEME.ok)),
    warn: toHex(rgbOf(t.warn, DEFAULT_THEME.warn)),
    bad: toHex(rgbOf(t.bad, DEFAULT_THEME.bad)),
  };
  for (const [k, v] of Object.entries(t.overrides ?? {})) {
    if (v && isHex(v)) tokens[k as TokenKey] = toHex(parseHex(v)!);
  }
  return tokens;
}

export function themeVars(t: Theme): Record<string, string> {
  const k = deriveTokens(t);
  const light = isLight(k.bg);
  const glow = clamp(t.glow, 0, 2);
  const glowAccent = glow >= 1 ? k.nova : mix(k.bg, k.nova, 0.35 + 0.65 * glow);
  const vars: Record<string, string> = {
    '--bg': k.bg,
    '--bg-deep': k.bgDeep,
    '--panel': k.panel,
    '--raised': k.raised,
    '--raised-2': k.raised2,
    '--fg': k.fg,
    '--fg-2': k.fg2,
    '--fg-3': k.fg3,
    '--nova': k.nova,
    '--nova-hi': k.novaHi,
    '--nova-ink': k.novaInk,
    '--ok': k.ok,
    '--warn': k.warn,
    '--bad': k.bad,
    '--fg-rgb': triple(k.fg),
    '--hl-rgb': light ? '0 0 0' : '255 255 255',
    '--bg-deep-rgb': triple(k.bgDeep),
    '--nova-rgb': triple(glow > 1 ? mix(k.nova, light ? '#000000' : '#ffffff', (glow - 1) * 0.25) : glowAccent),
    '--ok-rgb': triple(k.ok),
    '--warn-rgb': triple(k.warn),
    '--bad-rgb': triple(k.bad),
    '--r': `${clamp(Math.round(t.radius), 0, 16)}px`,
    '--r-panel': `${clamp(Math.round(t.radius * 1.5), 0, 20)}px`,
  };
  if (t.logoAccent) {
    vars['--logo-fill'] = k.nova;
    vars['--logo-fold-a'] = mix(k.nova, '#000000', 0.35);
    vars['--logo-fold-b'] = mix(k.nova, '#000000', 0.12);
    vars['--logo-rise'] = mix(k.nova, '#000000', 0.21);
  }
  return vars;
}

export function normalizeTheme(raw: unknown): Theme {
  const r = (raw && typeof raw === 'object' ? raw : {}) as Partial<Theme>;
  const pick = (v: unknown, d: string) => (typeof v === 'string' && isHex(v) ? toHex(parseHex(v)!) : d);
  const num = (v: unknown, d: number, lo: number, hi: number) => (typeof v === 'number' && isFinite(v) ? clamp(v, lo, hi) : d);
  const overrides: Theme['overrides'] = {};
  if (r.overrides && typeof r.overrides === 'object') {
    for (const key of Object.keys(TOKEN_LABELS) as TokenKey[]) {
      const v = (r.overrides as Record<string, unknown>)[key];
      if (typeof v === 'string' && isHex(v)) overrides[key] = toHex(parseHex(v)!);
    }
  }
  return {
    accent: pick(r.accent, DEFAULT_THEME.accent),
    bg: pick(r.bg, DEFAULT_THEME.bg),
    text: pick(r.text, DEFAULT_THEME.text),
    ok: pick(r.ok, DEFAULT_THEME.ok),
    warn: pick(r.warn, DEFAULT_THEME.warn),
    bad: pick(r.bad, DEFAULT_THEME.bad),
    overrides,
    depth: num(r.depth, 1, 0.3, 3),
    glow: num(r.glow, 1, 0, 2),
    logoAccent: typeof r.logoAccent === 'boolean' ? r.logoAccent : false,
    radius: num(r.radius, 2, 0, 16),
  };
}

export function sameTheme(a: Theme, b: Theme): boolean {
  return JSON.stringify(normalizeTheme(a)) === JSON.stringify(normalizeTheme(b));
}

const CACHE_KEY = 'nova-theme';

export function cacheTheme(t: Theme | null | undefined) {
  try {
    if (!t || sameTheme(normalizeTheme(t), DEFAULT_THEME)) localStorage.removeItem(CACHE_KEY);
    else localStorage.setItem(CACHE_KEY, JSON.stringify(normalizeTheme(t)));
  } catch {
  }
}

export function cachedTheme(): Theme | null {
  try {
    const raw = localStorage.getItem(CACHE_KEY);
    return raw ? normalizeTheme(JSON.parse(raw)) : null;
  } catch {
    return null;
  }
}

let applied: string[] = [];

export function applyTheme(t: Theme | null | undefined, root: HTMLElement = document.documentElement) {
  for (const k of applied) root.style.removeProperty(k);
  applied = [];
  const theme = normalizeTheme(t ?? DEFAULT_THEME);
  if (sameTheme(theme, DEFAULT_THEME)) {
    root.style.colorScheme = '';
    return;
  }
  const vars = themeVars(theme);
  for (const [k, v] of Object.entries(vars)) root.style.setProperty(k, v);
  applied = Object.keys(vars);
  root.style.colorScheme = isLight(vars['--bg']) ? 'light' : 'dark';
}

const CODE_PREFIX = 'NOVA-THEME:';

export function encodeTheme(t: Theme): string {
  const json = JSON.stringify(normalizeTheme(t));
  const b64 = btoa(String.fromCharCode(...new TextEncoder().encode(json)));
  return CODE_PREFIX + b64;
}

export function decodeTheme(code: string): Theme | null {
  const s = code.trim();
  if (!s.startsWith(CODE_PREFIX)) return null;
  try {
    const bin = atob(s.slice(CODE_PREFIX.length));
    const json = new TextDecoder().decode(Uint8Array.from(bin, (c) => c.charCodeAt(0)));
    return normalizeTheme(JSON.parse(json));
  } catch {
    return null;
  }
}

export function randomTheme(): Theme {
  const hue = Math.floor(Math.random() * 360);
  const hsl = (h: number, s: number, l: number) => {
    s /= 100;
    l /= 100;
    const f = (n: number) => {
      const k = (n + h / 30) % 12;
      return l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1));
    };
    return toHex([f(0) * 255, f(8) * 255, f(4) * 255]);
  };
  return {
    ...DEFAULT_THEME,
    accent: hsl(hue, 85, 60),
    bg: hsl(hue, 18, 5),
    text: hsl(hue, 20, 93),
    logoAccent: true,
  };
}
