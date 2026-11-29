import type { SystemInfo } from './types';

const GB = 1024 ** 3;

export async function browserSystemInfo(): Promise<SystemInfo> {
  let gpu = '';
  try {
    const gl = document.createElement('canvas').getContext('webgl');
    const ext = gl?.getExtension('WEBGL_debug_renderer_info');
    if (gl && ext) gpu = String(gl.getParameter(ext.UNMASKED_RENDERER_WEBGL));
    gpu = gpu.replace(/^ANGLE \(|\)$/g, '').split(',')[1]?.trim() || gpu;
    gpu = gpu.replace(/\s*Direct3D.*$/i, '').replace(/\(0x[0-9a-f]+\)/i, '').trim();
  } catch {
    gpu = '';
  }
  const nav = navigator as Navigator & { deviceMemory?: number };
  let disk = { quota: 0, usage: 0 };
  try {
    const est = await navigator.storage.estimate();
    disk = { quota: est.quota ?? 0, usage: est.usage ?? 0 };
  } catch {
  }
  return {
    os: /Windows NT 10/.test(navigator.userAgent) ? 'Windows 10/11' : navigator.platform,
    cpu: 'Определяется в настольной версии',
    cores: navigator.hardwareConcurrency || 0,
    ramTotal: (nav.deviceMemory ?? 0) * GB,
    ramFree: 0,
    gpu: gpu || 'Не удалось определить',
    diskFree: Math.max(0, disk.quota - disk.usage),
    diskTotal: disk.quota,
    diskMount: 'C:',
    uptime: Math.round(performance.now() / 1000),
  };
}
