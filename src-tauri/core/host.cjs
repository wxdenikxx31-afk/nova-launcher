'use strict';

const path = require('path');
const readline = require('readline');

const hostDir = process.env.NOVA_HOST_DIR;
const core = require(path.join(hostDir, 'resources', 'grandcore.node'));

const send = (msg) => process.stdout.write(JSON.stringify(msg) + '\n');

core.init({
  hostDir,
  onEvent(ev) {
    try {
      if (ev && typeof ev.type === 'string') send({ ev: ev.type, payload: ev });
    } catch {}
  },
});

const num = (v) => Number(v) || 0;
const str = (v) => String(v || '');

const channels = {
  'app:info': () => ({ version: core.version(), platform: process.platform }),
  'app:links': () => core.links(),
  'net:servers': () => core.fetchServers(),
  'net:news': () => core.fetchNews(),
  'net:article': (slug) => core.fetchArticle(str(slug)),
  'net:changelog': (sort, page, perPage) => core.fetchChangelog(str(sort) || 'newest', num(page) || 1, num(perPage) || 10),
  'servers:saved': () => ({ id: num(core.selectedServerId()), address: str(core.selectedServerAddress()) }),
  'servers:save': (id, address) => core.setSelectedServerId(num(id), str(address)) === true,
  'auth:state': () => core.authState(),
  'auth:restore': () => core.authRestore(),
  'auth:beginSignIn': (login, password) => core.authBeginSignIn(str(login), str(password)),
  'auth:verifyCode': (code, remember) => core.authVerifyCode(str(code), remember !== false),
  'auth:cancelSignIn': () => void core.authCancelSignIn(),
  'auth:signOut': () => void core.authSignOut(),
  'updater:check': () => void core.updaterCheck(),
  'updater:state': () => core.updaterState(),
  'game:status': () => core.gameStatus(),
  'game:play': () => void core.gamePlay(),
  'game:repair': () => void core.gameRepair(),
  'game:launchOffline': () => void core.gameLaunchOffline(),
  'game:cancel': () => void core.gameCancel(),
  'game:detectGta': () => core.detectGta(),
  'game:isValidGtaDir': (dir) => core.isValidGtaDir(str(dir)),
  'game:setGamePath': (dir) => ({ ok: core.setGamePath(str(dir)) }),
  'game:setServerId': (id) => void core.setServerId(num(id)),
  'ragemp:launch': (address) => core.ragempLaunch(str(address)),
  'ragemp:download': () => core.ragempDownload() === true,
  'ragemp:cancel': () => void core.ragempCancel(),
  'ragemp:runInstaller': () => core.ragempRunInstaller(),
  'ragemp:detect': () => core.ragempDetect(),
  'ragemp:savedPath': () => str(core.ragempSavedPath()),
  'ragemp:setPath': (dir) => core.ragempSetPath(str(dir)),
};

readline.createInterface({ input: process.stdin }).on('line', async (line) => {
  let msg;
  try {
    msg = JSON.parse(line);
  } catch {
    return;
  }
  const fn = channels[msg.ch];
  if (!fn) return send({ id: msg.id, ok: false, error: 'unknown channel ' + msg.ch });
  try {
    const result = await fn(...(Array.isArray(msg.args) ? msg.args : []));
    send({ id: msg.id, ok: true, result: result === undefined ? null : result });
  } catch (err) {
    send({ id: msg.id, ok: false, error: (err && err.message) || String(err) });
  }
});

process.stdin.on('end', () => {
  try {
    core.dispose();
  } catch {}
  process.exit(0);
});
