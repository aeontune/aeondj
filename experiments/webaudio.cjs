// Run with Node, playwright-core and installed Google Chrome. No devices needed.
const { chromium } = require('playwright-core');
const assert = require('node:assert/strict');

async function run() {
  const browser = await chromium.launch({ channel: 'chrome', headless: true });
  try {
    console.log('Chrome', browser.version());
    const page = await browser.newPage();
    const result = await page.evaluate(async () => {
      const rate = 48000;
      const duration = 8;
      const length = duration * rate;
      async function render(cue) {
        const ctx = new OfflineAudioContext(4, length, rate);
        const channels = ctx.createChannelMerger(4);
        channels.connect(ctx.destination);
        const tones = [[0.25, -0.75], [-0.5, 0.125]];
        for (let deck = 0; deck < 2; deck++) {
          const gain = ctx.createGain();
          const source = ctx.createBufferSource();
          source.buffer = ctx.createBuffer(2, length, rate);
          for (let side = 0; side < 2; side++) {
            source.buffer.getChannelData(side).fill(tones[deck][side]);
          }
          const curve = Float32Array.from({ length: 4097 }, (_, i) =>
            Math.sin((deck ? i : 4096 - i) * Math.PI / 8192) * 0.5);
          gain.gain.setValueCurveAtTime(curve, 0, duration);
          const split = source.connect(gain).connect(ctx.createChannelSplitter(2));
          split.connect(channels, 0, 0);
          split.connect(channels, 1, 1);
          if (deck === 1 && cue) {
            const monitor = source.connect(ctx.createChannelSplitter(2));
            monitor.connect(channels, 0, 2);
            monitor.connect(channels, 1, 3);
          }
          source.start(0);
        }
        const buffer = await ctx.startRendering();
        return Array.from({ length: 4 }, (_, i) => buffer.getChannelData(i));
      }
      const on = await render(true);
      const off = await render(false);
      let mainDelta = 0, cueError = 0, fadeError = 0;
      for (let i = 0; i < length; i++) {
        const angle = i * Math.PI / (2 * length);
        const a = Math.cos(angle) * 0.5, b = Math.sin(angle) * 0.5;
        mainDelta = Math.max(mainDelta, Math.abs(on[0][i] - off[0][i]), Math.abs(on[1][i] - off[1][i]));
        cueError = Math.max(cueError, Math.abs(on[2][i] + 0.5), Math.abs(on[3][i] - 0.125),
                            Math.abs(off[2][i]), Math.abs(off[3][i]));
        fadeError = Math.max(fadeError, Math.abs(on[0][i] - (0.25*a - 0.5*b)),
                             Math.abs(on[1][i] - (-0.75*a + 0.125*b)));
      }
      return { rate, length, channels: on.length, mainDelta, cueError, fadeError };
    });
    console.log(result);
    assert.equal(result.channels, 4);
    assert.equal(result.mainDelta, 0);
    assert.equal(result.cueError, 0);
    assert.ok(result.fadeError < 1e-5);
  } finally {
    await browser.close();
  }
}
run().catch(error => { console.error(error); process.exitCode = 1; });
