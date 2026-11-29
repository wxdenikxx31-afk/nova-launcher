export const VIEWBOX = '0 0 240 63';

export const N_STEM = 'M13.6 1.7H28.9L16.9 60.9H0Z';
export const N_FOLD = 'M31.5 7.6L34.6 12.8L54.9 60.2L54.4 60.9H38.3L26.1 32.5Z';
export const N_RISE = 'M50.8 1.7H66.6V6.4L56.3 53.6L45 27.9Z';
export const O =
  'M120.18 56.2A30.44 33.76 54.7 1 1 84.98 6.54A30.44 33.76 54.7 1 1 120.18 56.2ZM114.41 38.85A13.99 15.94 32.5 1 0 90.81 23.83A13.99 15.94 32.5 1 0 114.41 38.85Z';
export const V = 'M137.3 1.7H155.9L160.6 38.4L180.4 1.7H199.6L165.9 60.9H145.9Z';
export const A = 'M210.1 1.7H230.6L239.9 60.9H221.5L219.5 50.6H201.5L195.3 60.9H176.3ZM216.8 20.6L218.9 36.2H208.4Z';

export const N = [N_STEM, N_FOLD, N_RISE];
export const ALL = [N_STEM, N_FOLD, N_RISE, O, V, A];

export const MATERIALS = [
  { id: 'gold', name: 'Вайнвуд', edge: '#6a4f12' },
  { id: 'police', name: 'LSPD', edge: '#22242c' },
  { id: 'neon', name: 'Вайс-Сити', edge: '#3c1d63' },
  { id: 'cash', name: 'Наличные', edge: '#1d3a22' },
  { id: 'carbon', name: 'Карбон', edge: '#141518' },
  { id: 'graffiti', name: 'Граффити', edge: '#4f3c45' },
  { id: 'asphalt', name: 'Асфальт', edge: '#1f1c15' },
  { id: 'chrome', name: 'Хром', edge: '#4a4c50' },
  { id: 'camo', name: 'Форт-Занкудо', edge: '#25241a' },
  { id: 'sunset', name: 'Закат', edge: '#4c2026' },
  { id: 'plate', name: 'Рифлёнка', edge: '#3a3b3e' },
  { id: 'city', name: 'Ночной город', edge: '#26252a' },
] as const;

export type MaterialId = (typeof MATERIALS)[number]['id'];
export const materialUrl = (id: MaterialId) => `media/mat/${id}.webp`;
