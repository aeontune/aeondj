const { contextBridge, ipcRenderer } = require('electron');

contextBridge.exposeInMainWorld('aeondj', {
  enumerate: () => ipcRenderer.invoke('enumerate'),
  openVisuals: () => ipcRenderer.invoke('open-visuals'),
});
