import { invoke } from '@tauri-apps/api/core';
import { listen, type UnlistenFn } from '@tauri-apps/api/event';
import { getCurrentWindow } from '@tauri-apps/api/window';
import type {
  AppInfo, Article, AuthResult, AuthState, Bridge, ChangelogPage, FeedSource, GameStatus, Links, ModAction, ModsResult,
  NewsItem, PickResult, Profile, ServersResult, Settings, SystemInfo,
} from './types';

const toNative = (channel: string) => channel.replace(/\./g, ':');

export function createTauriBridge(): Bridge {
  const win = getCurrentWindow();

  return {
    runtime: 'tauri',
    app: {
      info: () => invoke<AppInfo>('app_info'),
      links: () => invoke<Links>('app_links'),
      minimize: () => win.minimize(),
      toggleMaximize: () => win.toggleMaximize(),
      close: () => win.close(),
      openExternal: (url) => invoke<boolean>('open_external', { url }),
      windowReady: () => invoke<void>('window_ready').catch(() => {}),
    },
    net: {
      servers: () => invoke<ServersResult>('net_servers'),
      news: () => invoke<{ ok: boolean; items: NewsItem[]; source?: FeedSource }>('net_news'),
      article: (slug) => invoke<Article>('net_article', { slug }),
      changelog: (page, perPage, server) => invoke<ChangelogPage>('net_changelog', { page, perPage, server: server ?? null }),
      launcherReleases: (page, perPage) => invoke<ChangelogPage>('net_launcher_releases', { page, perPage }),
    },
    mods: {
      list: () => invoke<ModsResult>('mods_list'),
      install: (id) => invoke<ModAction>('mods_install', { id }),
      remove: (id) => invoke<ModAction>('mods_remove', { id }),
    },
    session: {
      write: (context) => invoke<boolean>('session_write', { context }),
      clear: () => invoke<void>('session_clear'),
    },
    servers: {
      saved: () => invoke<{ id: number; address: string }>('servers_saved'),
      save: (id, address) => invoke<boolean>('servers_save', { id, address }),
    },
    auth: {
      state: () => invoke<AuthState>('auth_state'),
      restore: () => invoke<AuthResult>('auth_restore'),
      beginSignIn: (login, password) => invoke<AuthResult>('auth_begin', { login, password }),
      verifyCode: (code, remember) => invoke<AuthResult>('auth_verify', { code, remember }),
      beginRegistration: (login, email, password) => invoke<AuthResult>('auth_register_begin', { login, email, password }),
      verifyRegistration: (code, remember) => invoke<AuthResult>('auth_register_verify', { code, remember }),
      cancelSignIn: () => invoke('auth_cancel'),
      signOut: () => invoke('auth_sign_out'),
      profile: () => invoke<Profile | null>('auth_profile'),
      revokeSession: (id) => invoke<boolean>('auth_revoke_session', { id }),
      beginRecovery: (email) => invoke<AuthResult>('auth_recovery_begin', { email }),
      finishRecovery: (code, password) => invoke<AuthResult>('auth_recovery_finish', { code, password }),
    },
    game: {
      status: () => invoke<GameStatus>('game_status'),
      play: (serverId) => invoke('game_play', { serverId }),
      repair: () => invoke('game_repair'),
      cancel: () => invoke('game_cancel'),
      pause: (paused) => invoke('game_pause', { paused }),
      detectGta: () => invoke<string>('game_detect_gta'),
      pickGta: () => invoke<PickResult>('game_pick_gta'),
      pickRagemp: () => invoke<PickResult>('game_pick_ragemp'),
    },
    updater: {
      check: () => invoke('updater_check'),
    },
    system: {
      info: () => invoke<SystemInfo>('system_info'),
    },
    settings: {
      load: () => invoke<Partial<Settings>>('settings_load'),
      save: (settings) => invoke('settings_save', { settings }),
    },
    on(channel, cb) {
      let off: UnlistenFn | null = null;
      let dead = false;
      listen(toNative(channel), (e) => cb(e.payload as never)).then((fn) => {
        if (dead) fn();
        else off = fn;
      });
      return () => {
        dead = true;
        off?.();
      };
    },
  };
}
