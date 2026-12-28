#!/usr/bin/env node
'use strict';

// npm postinstall: make sure the native `mdm` binary is available.
//  1. a bundled binary in bin/native/<platform>-<arch>/mdm is used as is;
//  2. otherwise cargo builds it from the crates in this package (Rust required);
//  3. $MDM_SKIP_BUILD=1 skips the build (and the launcher can use $MDM_BINARY).
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');

const root = path.resolve(__dirname, '..');
const exe = process.platform === 'win32' ? 'mdm.exe' : 'mdm';
const platformKey = `${process.platform}-${process.arch}`;
const bundled = path.join(root, 'bin', 'native', platformKey, exe);
const built = path.join(root, 'target', 'release', exe);

function makeExecutable(file) {
  if (process.platform !== 'win32') {
    try {
      fs.chmodSync(file, 0o755);
    } catch {
      // not fatal: npm may have set the mode already
    }
  }
}

if (fs.existsSync(bundled)) {
  makeExecutable(bundled);
  console.log(`[mdm] using the bundled binary: ${bundled}`);
  process.exit(0);
}

if (process.env.MDM_SKIP_BUILD) {
  console.log('[mdm] MDM_SKIP_BUILD is set: skipping the native build.');
  process.exit(0);
}

const cargo = process.env.CARGO || 'cargo';
const probe = spawnSync(cargo, ['--version'], { stdio: 'ignore' });
if (probe.error || probe.status !== 0) {
  if (fs.existsSync(built)) {
    makeExecutable(built);
    console.warn(`[mdm] cargo was not found; using the existing binary ${built}`);
    process.exit(0);
  }
  console.warn('[mdm] cargo (Rust) was not found, so the native binary could not be built.');
  console.warn('[mdm] Install Rust from https://rustup.rs and run `npm run build`, or point MDM_BINARY');
  console.warn('[mdm] at a prebuilt mdm executable.');
  process.exit(0);
}

console.log(`[mdm] building the native binary (${platformKey}) with cargo...`);
const build = spawnSync(
  cargo,
  ['build', '--release', '--locked', '-p', 'mdm-terminal'],
  { cwd: root, stdio: 'inherit' },
);
if (build.error) {
  console.error(`[mdm] could not start cargo: ${build.error.message}`);
  process.exit(1);
}
if (build.status !== 0) {
  console.error('[mdm] cargo build failed.');
  process.exit(build.status || 1);
}
if (!fs.existsSync(built)) {
  console.error(`[mdm] the build finished but ${built} is missing.`);
  process.exit(1);
}
makeExecutable(built);
console.log(`[mdm] ready: ${built}`);
