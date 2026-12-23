#!/usr/bin/env node
const { spawnSync } = require('child_process');
const fs = require('fs');
const path = require('path');

const ext = process.platform === 'win32' ? '.exe' : '';
const bin = path.join(__dirname, `vidu-cli${ext}`);

if (!fs.existsSync(bin)) {
  console.error('Fork binary not found. From the package directory, run: npm run install-binary -- v<major>.<minor>.<patch>');
  process.exit(1);
}

const result = spawnSync(bin, process.argv.slice(2), { stdio: 'inherit' });
if (result.error) {
  console.error(`Failed to run vidu-cli: ${result.error.message}`);
  process.exit(1);
}
process.exit(result.status ?? 1);
