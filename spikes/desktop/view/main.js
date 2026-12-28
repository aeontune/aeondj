const bridge = window.aeondj ?? {
  enumerate: () => window.__TAURI__.core.invoke('enumerate'),
  openVisuals: () => window.__TAURI__.core.invoke('open_visuals'),
};

const output = document.querySelector('#result');
const status = document.querySelector('#status');
const enumerate = document.querySelector('#enumerate');

enumerate.addEventListener('click', async () => {
  enumerate.disabled = true;
  const start = performance.now();
  output.textContent = '';
  status.textContent = 'Enumerating…';
  try {
    output.textContent = await bridge.enumerate();
    status.textContent = `Enumeration complete in ${Math.round(performance.now() - start)} ms`;
  } catch {
    status.textContent = 'Enumeration failed. Check that the matching native probe is packaged.';
  } finally {
    enumerate.disabled = false;
  }
});

document.querySelector('#visuals').addEventListener('click', async () => {
  try {
    await bridge.openVisuals();
  } catch {
    status.textContent = 'The render workload window could not open.';
  }
});
