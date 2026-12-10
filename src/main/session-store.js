// Persists the Moodle web service token (never the password), encrypted with
// the OS keychain via Electron's safeStorage (DPAPI on Windows).

const fs = require('node:fs');
const path = require('node:path');
const { app, safeStorage } = require('electron');

const file = () => path.join(app.getPath('userData'), 'session.json');

function readRaw() {
  try {
    return JSON.parse(fs.readFileSync(file(), 'utf8'));
  } catch {
    return {};
  }
}

function writeRaw(data) {
  fs.mkdirSync(path.dirname(file()), { recursive: true });
  fs.writeFileSync(file(), JSON.stringify(data));
}

async function load() {
  const raw = readRaw();
  const result = { siteUrl: raw.siteUrl || null, username: raw.username || '' };
  if (!raw.token) return result;
  try {
    const { result: token, shouldReEncrypt } = await safeStorage.decryptStringAsync(Buffer.from(raw.token, 'base64'));
    if (shouldReEncrypt) await save({ ...result, token, remember: true });
    return { ...result, token };
  } catch {
    return result; // keychain changed or file corrupted: just ask to log in again
  }
}

async function save({ siteUrl, token, username, remember }) {
  const data = { siteUrl, username };
  if (remember && token && (await safeStorage.isAsyncEncryptionAvailable())) {
    data.token = (await safeStorage.encryptStringAsync(token)).toString('base64');
  }
  writeRaw(data);
}

function clearToken() {
  const { siteUrl, username } = readRaw();
  writeRaw({ siteUrl, username });
}

module.exports = { load, save, clearToken };
