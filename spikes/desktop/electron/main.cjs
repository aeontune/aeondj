const { app, BrowserWindow, ipcMain } = require('electron');
const { execFile } = require('node:child_process');
const path = require('node:path');
const { promisify } = require('node:util');

const runFile = promisify(execFile);
const filename = process.platform === 'win32' ? 'aeondj-diagnostic.exe' : 'aeondj-diagnostic';
const assets = path.join(__dirname, '..', 'view');
const probeDirectory = app.isPackaged ? process.resourcesPath : path.join(__dirname, '..', 'stage');

let control;
let visuals;

function openWindow(page, preload) {
  const window = new BrowserWindow({
    width: 800,
    height: 560,
    webPreferences: { contextIsolation: true, sandbox: true, preload },
  });
  window.webContents.setWindowOpenHandler(() => ({ action: 'deny' }));
  window.webContents.on('will-navigate', (event) => event.preventDefault());
  void window.loadFile(path.join(assets, page));
  return window;
}

function verifySender(event) {
  if (event.senderFrame !== control?.webContents.mainFrame) {
    throw new Error('Unrecognized host trial sender');
  }
}

ipcMain.handle('enumerate', async (event) => {
  verifySender(event);
  const { stdout } = await runFile(path.join(probeDirectory, filename), ['--json'], {
    maxBuffer: 1024 * 1024,
    timeout: 15_000,
    windowsHide: true,
  });
  return stdout;
});

ipcMain.handle('open-visuals', (event) => {
  verifySender(event);
  if (visuals) {
    visuals.focus();
    return;
  }
  visuals = openWindow('visuals.html');
  visuals.on('closed', () => { visuals = undefined; });
});

app.whenReady().then(() => {
  control = openWindow('index.html', path.join(__dirname, 'preload.cjs'));
  control.on('closed', () => app.quit());
});
