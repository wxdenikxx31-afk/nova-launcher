import { defineConfig, type Plugin } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import { fileURLToPath } from 'node:url';

const host = process.env.TAURI_DEV_HOST;

function classicScript(): Plugin {
  return {
    name: 'classic-script',
    enforce: 'post',
    transformIndexHtml: (html) =>
      html.replace(/<script type="module" crossorigin src="([^"]+)"><\/script>/, '<script defer src="$1"></script>'),
  };
}

export default defineConfig(({ mode }) => {
  const electron = mode === 'electron';
  return {
    base: './',
    plugins: [svelte(), electron && classicScript()],
    resolve: {
      alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) },
    },
    clearScreen: false,
    server: {
      port: 5180,
      strictPort: true,
      host: host || false,
      watch: { ignored: ['**/src-tauri/**'] },
    },
    build: {
      target: 'chrome120',
      outDir: electron ? 'dist-electron' : 'dist',
      assetsInlineLimit: 0,
      reportCompressedSize: false,
      modulePreload: !electron,
      rollupOptions: electron ? { output: { format: 'iife', inlineDynamicImports: true } } : undefined,
    },
  };
});
