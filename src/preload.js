const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('moosle', {
  restoreSession: () => ipcRenderer.invoke('session:restore'),
  login: (creds) => ipcRenderer.invoke('session:login', creds),
  logout: () => ipcRenderer.invoke('session:logout'),
  loadDashboard: () => ipcRenderer.invoke('data:dashboard'),
  openExternal: (url) => ipcRenderer.invoke('shell:open', url),
});
