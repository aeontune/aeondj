import { execFileSync } from 'node:child_process';
import { copyFileSync, mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url));
const supportedTargets = new Map([
  ['win32:x64', 'x86_64-pc-windows-msvc'],
  ['darwin:arm64', 'aarch64-apple-darwin'],
]);
const target = supportedTargets.get(`${process.platform}:${process.arch}`);
if (!target) throw new Error('Build on Windows x64 or Apple Silicon with matching Node and Rust.');

const extension = process.platform === 'win32' ? '.exe' : '';
const executable = `aeondj-diagnostic${extension}`;
const crate = resolve(root, '../native');
execFileSync('cargo', ['build', '--release', '--target', target, '--bin', 'aeondj-diagnostic'], {
  cwd: crate,
  stdio: 'inherit',
});
const built = join(crate, 'target', target, 'release', executable);

const stages = [
  ['stage', executable],
  ['src-tauri/binaries', `aeondj-diagnostic-${target}${extension}`],
];
for (const [directory, filename] of stages) {
  const destination = join(root, directory);
  mkdirSync(destination, { recursive: true });
  copyFileSync(built, join(destination, filename));
}

// The comparison uses a generated flat icon, with no product assets.
const icons = join(root, 'src-tauri/icons');
mkdirSync(icons, { recursive: true });
const cli = join(root, 'node_modules', '@tauri-apps', 'cli', 'tauri.js');
const iconSvg = join(icons, 'trial.svg');
writeFileSync(iconSvg, '<svg xmlns="http://www.w3.org/2000/svg" width="512" height="512" viewBox="0 0 512 512"><rect width="512" height="512" rx="72" fill="#101b20"/><circle cx="256" cy="256" r="152" fill="#51d2a0"/><circle cx="256" cy="256" r="48" fill="#101b20"/></svg>');
execFileSync(process.execPath, [cli, 'icon', iconSvg, '--output', icons], { cwd: root, stdio: 'inherit' });
