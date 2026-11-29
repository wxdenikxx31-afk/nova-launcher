const nf = new Intl.NumberFormat('ru-RU');

export const num = (n: number) => nf.format(Math.round(n));

export function money(n: number) {
  return '$' + nf.format(Math.round(n));
}

export function bytes(n: number, digits = 1) {
  if (!Number.isFinite(n) || n <= 0) return '0 Б';
  const units = ['Б', 'КБ', 'МБ', 'ГБ', 'ТБ'];
  const i = Math.min(units.length - 1, Math.floor(Math.log(n) / Math.log(1024)));
  const v = n / 1024 ** i;
  return `${v.toFixed(i < 2 ? 0 : digits).replace('.', ',')} ${units[i]}`;
}

export function plural(n: number, one: string, few: string, many: string) {
  const a = Math.abs(n) % 100;
  const b = a % 10;
  if (a > 10 && a < 20) return many;
  if (b > 1 && b < 5) return few;
  if (b === 1) return one;
  return many;
}

export function duration(seconds: number) {
  if (!Number.isFinite(seconds) || seconds < 0) return '—';
  const s = Math.round(seconds);
  if (s < 60) return `${s} с`;
  const m = Math.floor(s / 60);
  if (m < 60) return `${m} мин ${s % 60 ? `${s % 60} с` : ''}`.trim();
  const h = Math.floor(m / 60);
  return `${h} ч ${m % 60} мин`;
}

export function waitTime(queue: number) {
  const minutes = Math.max(1, Math.round(queue * 0.11));
  return minutes < 60
    ? `~${minutes} ${plural(minutes, 'минута', 'минуты', 'минут')}`
    : `~${Math.floor(minutes / 60)} ч ${minutes % 60} мин`;
}

const MONTHS = ['января', 'февраля', 'марта', 'апреля', 'мая', 'июня', 'июля', 'августа', 'сентября', 'октября', 'ноября', 'декабря'];
const MONTHS_SHORT = ['янв', 'фев', 'мар', 'апр', 'мая', 'июн', 'июл', 'авг', 'сен', 'окт', 'ноя', 'дек'];

function toDate(v: string | Date) {
  const d = typeof v === 'string' ? new Date(v) : v;
  return Number.isNaN(d.getTime()) ? null : d;
}

export function dateLong(v: string) {
  const d = toDate(v);
  return d ? `${d.getDate()} ${MONTHS[d.getMonth()]} ${d.getFullYear()}` : '';
}

export function dateShort(v: string) {
  const d = toDate(v);
  return d ? `${d.getDate()} ${MONTHS_SHORT[d.getMonth()]}` : '';
}

export function ago(v: string, now = Date.now()) {
  const d = toDate(v);
  if (!d) return '';
  const diff = Math.max(0, now - d.getTime()) / 1000;
  if (diff < 60) return 'только что';
  const m = Math.floor(diff / 60);
  if (m < 60) return `${m} ${plural(m, 'минуту', 'минуты', 'минут')} назад`;
  const h = Math.floor(m / 60);
  if (h < 24) return `${h} ${plural(h, 'час', 'часа', 'часов')} назад`;
  const days = Math.floor(h / 24);
  if (days === 1) return 'вчера';
  if (days < 7) return `${days} ${plural(days, 'день', 'дня', 'дней')} назад`;
  return dateShort(v);
}

export function initials(name: string) {
  return name
    .split(/[\s._@-]+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((p) => p[0]!.toUpperCase())
    .join('') || 'N';
}
