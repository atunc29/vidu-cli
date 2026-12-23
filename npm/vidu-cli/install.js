#!/usr/bin/env node
const { createHash } = require('node:crypto');
const { createWriteStream } = require('node:fs');
const { chmod, mkdir, mkdtemp, open, rename, rm } = require('node:fs/promises');
const path = require('node:path');
const { Readable } = require('node:stream');
const { pipeline } = require('node:stream/promises');

const REPOSITORY = 'atunc29/vidu-cli';
const PLATFORM_ASSETS = new Map([
  ['darwin-arm64', 'vidu-cli-darwin-arm64'],
  ['darwin-x64', 'vidu-cli-darwin-x64'],
  ['linux-x64', 'vidu-cli-linux-x64'],
  ['linux-arm64', 'vidu-cli-linux-arm64'],
  ['win32-x64', 'vidu-cli-win32-x64.exe'],
]);
const ASSET_HOSTS = new Set(['release-assets.githubusercontent.com', 'objects.githubusercontent.com']);
const MAX_REDIRECTS = 3;
const MAX_ASSET_BYTES = 100 * 1024 * 1024;
const RELEASE_TAG = /^v(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}(?:-[0-9a-z-]+(?:\.[0-9a-z-]+)*)?(?:\+[0-9a-z-]+(?:\.[0-9a-z-]+)*)?$/i;
const USAGE = 'Usage: npm run install-binary -- v<major>.<minor>.<patch>';

async function getReleaseAsset(tag, assetName, request) {
  const url = `https://api.github.com/repos/${REPOSITORY}/releases/tags/${tag}`;
  const response = await request(url, { headers: { Accept: 'application/vnd.github+json' } });
  if (response.status !== 200) {
    await response.body?.cancel();
    throw new Error(`Cannot read ${REPOSITORY} release metadata (HTTP ${response.status})`);
  }
  const release = await response.json();
  if (release?.tag_name !== decodeURIComponent(tag) || release.draft !== false || !Array.isArray(release.assets)) {
    throw new Error('GitHub did not return the requested published release');
  }
  const matches = release.assets.filter((asset) => asset?.name === assetName);
  if (matches.length !== 1 || matches[0].state !== 'uploaded') {
    throw new Error(`Expected one uploaded release asset named ${assetName}`);
  }
  const { digest, size } = matches[0];
  if (typeof digest !== 'string' || !/^sha256:[0-9a-f]{64}$/.test(digest)) {
    throw new Error(`GitHub did not provide a valid SHA-256 digest for ${assetName}`);
  }
  if (!Number.isSafeInteger(size) || size <= 0 || size > MAX_ASSET_BYTES) {
    throw new Error(`Invalid GitHub release asset size for ${assetName}`);
  }
  return { digest: digest.slice('sha256:'.length), size };
}

async function getDownload(url, request) {
  for (let redirects = 0; redirects <= MAX_REDIRECTS; redirects++) {
    const response = await request(url);
    if (response.status === 200 && response.body) return response.body;

    const location = response.headers.get('location');
    await response.body?.cancel();
    if (![301, 302, 303, 307, 308].includes(response.status) || !location) {
      throw new Error(`Cannot download the fork release asset (HTTP ${response.status})`);
    }
    if (redirects === MAX_REDIRECTS) throw new Error('Too many release asset redirects');
    const target = new URL(location, url);
    if (target.protocol !== 'https:' || target.port || target.username || target.password ||
        !ASSET_HOSTS.has(target.hostname)) {
      throw new Error('Refusing release asset redirect outside GitHub HTTPS asset hosts');
    }
    url = target.href;
  }
}

async function writeVerifiedAsset(body, pending, { digest, size }, platform) {
  const hash = createHash('sha256');
  let received = 0;
  await pipeline(Readable.fromWeb(body), async function* (source) {
    for await (const chunk of source) {
      received += chunk.length;
      if (received > size) throw new Error('Release asset exceeds its declared size');
      hash.update(chunk);
      yield chunk;
    }
  }, createWriteStream(pending, { flags: 'wx', mode: 0o600 }));
  if (received !== size || hash.digest('hex') !== digest) {
    throw new Error('Release asset size or SHA-256 digest did not match GitHub metadata');
  }
  if (platform !== 'win32') await chmod(pending, 0o755);
  const file = await open(pending, 'r+');
  try {
    await file.sync();
  } finally {
    await file.close();
  }
}

async function install(tagName, {
  platform = process.platform,
  arch = process.arch,
  binDir = path.join(__dirname, 'bin'),
  fetchImpl = globalThis.fetch,
} = {}) {
  if (typeof tagName !== 'string' || tagName.length > 128 || tagName[0] !== 'v' || !RELEASE_TAG.test(tagName)) {
    throw new Error(USAGE);
  }
  const assetName = PLATFORM_ASSETS.get(`${platform}-${arch}`);
  if (!assetName) throw new Error(`Unsupported platform: ${platform}-${arch}`);

  const tag = encodeURIComponent(tagName);
  const signal = AbortSignal.timeout(120_000);
  const request = (url, options) => fetchImpl(url, { ...options, signal, redirect: 'manual' });
  const asset = await getReleaseAsset(tag, assetName, request);
  const url = `https://github.com/${REPOSITORY}/releases/download/${tag}/${assetName}`;
  const dest = path.join(binDir, platform === 'win32' ? 'vidu-cli.exe' : 'vidu-cli');

  await mkdir(binDir, { recursive: true });
  const tempDir = await mkdtemp(path.join(binDir, '.vidu-install-'));
  try {
    const pending = path.join(tempDir, 'binary');
    await writeVerifiedAsset(await getDownload(url, request), pending, asset, platform);
    // Same filesystem: replace in one operation, never unlink the installed binary first.
    await rename(pending, dest);
  } finally {
    await rm(tempDir, { recursive: true, force: true }).catch((error) => {
      console.warn(`Could not remove installer temporary files: ${error.message}`);
    });
  }
  return dest;
}

if (require.main === module) {
  const args = process.argv.slice(2);
  if (args.length !== 1) {
    console.error(USAGE);
    process.exitCode = 1;
  } else {
    install(args[0]).then((dest) => {
      console.log(`Installed ${REPOSITORY} ${args[0]} at ${dest}`);
    }).catch((error) => {
      console.error(`Installation failed: ${error.message}`);
      process.exitCode = 1;
    });
  }
}

module.exports = { install };
