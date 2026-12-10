const path = require('node:path');
const { app, BrowserWindow, ipcMain, shell } = require('electron');
const { MoodleClient, MoodleError } = require('./moodle-client');
const sessionStore = require('./session-store');

const DEFAULT_SITE = process.env.MOOSLE_SITE || 'https://portal.itas.ca';

let client = null;

function createWindow() {
  const win = new BrowserWindow({
    width: 1100,
    height: 760,
    minWidth: 720,
    minHeight: 500,
    title: 'Moosle',
    backgroundColor: '#f6f7f9',
    autoHideMenuBar: true,
    webPreferences: {
      preload: path.join(__dirname, '..', 'preload.js'),
      contextIsolation: true,
      sandbox: true,
      nodeIntegration: false,
    },
  });

  // Open course/assignment links in the user's real browser.
  win.webContents.setWindowOpenHandler(({ url }) => {
    if (/^https?:\/\//.test(url)) shell.openExternal(url);
    return { action: 'deny' };
  });
  win.webContents.on('will-navigate', (e) => e.preventDefault());

  win.loadFile(path.join(__dirname, '..', 'renderer', 'index.html'));
}

// Wrap handlers so errors reach the renderer as plain data instead of
// Electron's opaque "Error invoking remote method" strings.
function handle(channel, fn) {
  ipcMain.handle(channel, async (_e, ...args) => {
    try {
      return { ok: true, data: await fn(...args) };
    } catch (err) {
      if (err instanceof MoodleError && err.code === 'invalidtoken') {
        client = null;
        sessionStore.clearToken();
      }
      return { ok: false, error: err.message, code: err.code || 'error' };
    }
  });
}

function requireClient() {
  if (!client) throw new MoodleError('Your session has expired. Please log in again.', 'invalidtoken');
  return client;
}

handle('session:restore', async () => {
  const saved = await sessionStore.load();
  const result = { siteUrl: saved.siteUrl || DEFAULT_SITE, username: saved.username || '' };
  if (!saved.token) return result;
  const candidate = new MoodleClient(saved.siteUrl, saved.token);
  try {
    const info = await candidate.getSiteInfo();
    client = candidate;
    return { ...result, user: summarizeUser(info) };
  } catch (err) {
    if (err.code === 'invalidtoken') sessionStore.clearToken();
    else throw err; // e.g. offline: surface it rather than silently logging out
    return result;
  }
});

handle('session:login', async ({ siteUrl, username, password, remember }) => {
  const candidate = new MoodleClient(siteUrl);
  await candidate.login(username, password);
  const info = await candidate.getSiteInfo();
  client = candidate;
  await sessionStore.save({ siteUrl: candidate.siteUrl, token: candidate.token, username, remember });
  return { siteUrl: candidate.siteUrl, user: summarizeUser(info) };
});

handle('session:logout', async () => {
  client = null;
  sessionStore.clearToken();
});

handle('data:dashboard', async () => {
  const c = requireClient();
  const courses = await c.getCourses();
  const assignments = await c.getUpcomingAssignments(courses);
  return { courses, assignments, fetchedAt: Date.now() };
});

handle('shell:open', async (url) => {
  if (typeof url === 'string' && /^https?:\/\//.test(url)) await shell.openExternal(url);
});

function summarizeUser(info) {
  return {
    id: info.userid,
    fullname: info.fullname,
    username: info.username,
    picture: info.userpictureurl,
    sitename: info.sitename,
  };
}

app.whenReady().then(() => {
  createWindow();
  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow();
  });
});

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') app.quit();
});
