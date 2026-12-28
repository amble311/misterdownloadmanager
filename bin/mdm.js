#!/usr/bin/env node
'use strict';

// Launches the native `mdm` binary for this platform: a bundled prebuilt binary if there is
// one, the release (or debug) binary built by cargo, or the path in $MDM_BINARY. When no
// binary is there yet (npm install never runs build scripts now), the first run builds it from
// the bundled sources when Rust is installed.
const { spawn, spawnSync } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const exe = process.platform === 'win32' ? 'mdm.exe' : 'mdm';
const platformKey = `${process.platform}-${process.arch}`;
const bundled = path.join(root, 'bin', 'native', platformKey, exe);
const built = path.join(root, 'target', 'release', exe);

function candidates() {
  const list = [];
  if (process.env.MDM_BINARY) list.push(process.env.MDM_BINARY);
  list.push(bundled, built, path.join(root, 'target', 'debug', exe));
  return list;
}

function findBinary() {
  for (const file of candidates()) {
    try {
      if (fs.statSync(file).isFile()) return file;
    } catch {
      // try the next candidate
    }
  }
  return null;
}

function buildNative() {
  const cargo = process.env.CARGO || 'cargo';
  if (!fs.existsSync(path.join(root, 'Cargo.toml'))) return false;
  const probe = spawnSync(cargo, ['--version'], { stdio: 'ignore' });
  if (probe.error || probe.status !== 0) return false;
  console.error('[mdm] native binary not built yet: building it with cargo (this happens once)...');
  const build = spawnSync(
    cargo,
    ['build', '--release', '--locked', '-p', 'mdm-terminal'],
    { cwd: root, stdio: 'inherit' },
  );
  if (build.error || build.status !== 0) return false;
  if (!fs.existsSync(built)) return false;
  if (process.platform !== 'win32') {
    try {
      fs.chmodSync(built, 0o755);
    } catch {
      // not fatal
    }
  }
  return true;
}

let binary = findBinary();
if (!binary && !process.env.MDM_BINARY && buildNative()) {
  binary = findBinary();
}
if (!binary) {
  console.error('mdm: the native binary is not installed.');
  console.error('  Run `npm run build` (needs Rust: https://rustup.rs) or set MDM_BINARY to mdm.');
  process.exit(127);
}

const child = spawn(binary, process.argv.slice(2), { stdio: 'inherit' });

// Keep the launcher alive while the download handles Ctrl+C (it pauses and saves its state),
// and pass the signal on so the child sees it too.
for (const signal of ['SIGINT', 'SIGTERM', 'SIGHUP']) {
  try {
    process.on(signal, () => {
      try {
        child.kill(signal);
      } catch {
        // the child already ended
      }
    });
  } catch {
    // signal not supported on this platform
  }
}

child.on('error', (error) => {
  console.error(`mdm: cannot run ${binary}: ${error.message}`);
  process.exit(1);
});

child.on('exit', (code, signal) => {
  if (signal) {
    const number = os.constants.signals ? os.constants.signals[signal] : undefined;
    process.exit(typeof number === 'number' ? 128 + number : 1);
  }
  process.exit(code === null ? 1 : code);
});
