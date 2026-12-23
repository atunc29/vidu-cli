const assert = require('node:assert/strict');
const { createHash } = require('node:crypto');
const { mkdtemp, readdir, readFile, rm, stat, writeFile } = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');
const { test } = require('node:test');
const { install } = require('../install.js');

const tag = 'v1.2.3-rc.1';
const assetName = 'vidu-cli-linux-x64';
const bytes = Buffer.from('new binary');
const digest = `sha256:${createHash('sha256').update(bytes).digest('hex')}`;
const metadataUrl = `https://api.github.com/repos/atunc29/vidu-cli/releases/tags/${tag}`;
const downloadUrl = `https://github.com/atunc29/vidu-cli/releases/download/${tag}/${assetName}`;
const cdnUrl = 'https://release-assets.githubusercontent.com/asset?signature=test';
const asset = { name: assetName, digest, size: bytes.length, state: 'uploaded' };
const release = { tag_name: tag, draft: false, assets: [asset] };

async function existingBinary(t, filename = 'vidu-cli') {
  const binDir = await mkdtemp(path.join(os.tmpdir(), 'vidu-install-test-'));
  t.after(() => rm(binDir, { recursive: true, force: true }));
  const dest = path.join(binDir, filename);
  await writeFile(dest, 'existing binary');
  return { binDir, dest };
}

function responseSequence(entries) {
  let requests = 0;
  return {
    calls: () => requests,
    async fetchImpl(url, options) {
      const entry = entries[requests++];
      assert.ok(entry, `Unexpected request for ${url}`);
      assert.equal(url, entry[0]);
      assert.equal(options.redirect, 'manual');
      assert.ok(options.signal instanceof AbortSignal);
      return entry[1];
    },
  };
}

function redirect(location) {
  return new Response(null, { status: 302, headers: { location } });
}

test('installs only the exact fork release bytes after a GitHub CDN redirect', async (t) => {
  const { binDir, dest } = await existingBinary(t);
  const { fetchImpl, calls } = responseSequence([
    [metadataUrl, Response.json(release)],
    [downloadUrl, redirect(cdnUrl)],
    [cdnUrl, new Response(bytes)],
  ]);
  assert.equal(await install(tag, { platform: 'linux', arch: 'x64', binDir, fetchImpl }), dest);
  assert.equal(calls(), 3);
  assert.deepEqual(await readFile(dest), bytes);
  assert.deepEqual(await readdir(binDir), ['vidu-cli']);
  if (process.platform !== 'win32') assert.equal((await stat(dest)).mode & 0o777, 0o755);
});

for (const [platform, arch, name] of [
  ['darwin', 'arm64', 'vidu-cli-darwin-arm64'],
  ['darwin', 'x64', 'vidu-cli-darwin-x64'],
  ['linux', 'arm64', 'vidu-cli-linux-arm64'],
  ['win32', 'x64', 'vidu-cli-win32-x64.exe'],
]) {
  test(`selects the exact ${platform}/${arch} artifact`, async (t) => {
    const { binDir, dest } = await existingBinary(t, platform === 'win32' ? 'vidu-cli.exe' : 'vidu-cli');
    const { fetchImpl, calls } = responseSequence([
      [metadataUrl, Response.json({ ...release, assets: [asset, { ...asset, name }] })],
      [`https://github.com/atunc29/vidu-cli/releases/download/${tag}/${name}`, new Response(bytes)],
    ]);
    assert.equal(await install(tag, { platform, arch, binDir, fetchImpl }), dest);
    assert.equal(calls(), 2);
    assert.deepEqual(await readFile(dest), bytes);
  });
}

const metadataFailure = [
  ['no fork release', null, /metadata \(HTTP 404\)/],
  ['changed tag', { ...release, tag_name: 'v1.2.4' }, /requested published release/],
  ['draft', { ...release, draft: true }, /requested published release/],
  ['missing asset', { ...release, assets: [] }, /Expected one uploaded release asset/],
  ['duplicate asset', { ...release, assets: [asset, asset] }, /Expected one uploaded release asset/],
  ['missing digest', { ...release, assets: [{ ...asset, digest: null }] }, /valid SHA-256 digest/],
  ['malformed digest', { ...release, assets: [{ ...asset, digest: `${digest}00` }] }, /valid SHA-256 digest/],
  ['missing size', { ...release, assets: [{ ...asset, size: null }] }, /Invalid GitHub release asset size/],
];

for (const [label, metadata, message] of metadataFailure) {
  test(`${label} fails without a download or a binary change`, async (t) => {
    const { binDir, dest } = await existingBinary(t);
    const { fetchImpl, calls } = responseSequence([
      [metadataUrl, metadata ? Response.json(metadata) : new Response(null, { status: 404 })],
    ]);
    await assert.rejects(install(tag, { platform: 'linux', arch: 'x64', binDir, fetchImpl }), message);
    assert.equal(calls(), 1);
    assert.equal(await readFile(dest, 'utf8'), 'existing binary');
    assert.deepEqual(await readdir(binDir), ['vidu-cli']);
  });
}

const downloadFailure = [
  ['same-length wrong bytes', () => new Response(Buffer.alloc(bytes.length)), /digest did not match/],
  ['truncated download', () => new Response(bytes.subarray(0, -1)), /size or SHA-256 digest did not match/],
  ['oversized download', () => new Response(Buffer.alloc(bytes.length + 1)), /exceeds its declared size/],
  ['interrupted stream', () => new Response(new ReadableStream({
    start(controller) { controller.error(new Error('download interrupted')); },
  })), /download interrupted/],
  ['HTTP error', () => new Response(null, { status: 500 }), /download the fork release asset/],
  ['third-party redirect', () => redirect('https://example.com/asset'), /redirect outside GitHub HTTPS/],
  ['another repository redirect', () => redirect('https://github.com/another/repo/releases/asset'), /redirect outside GitHub HTTPS/],
  ['insecure redirect', () => redirect('http://release-assets.githubusercontent.com/asset'), /redirect outside GitHub HTTPS/],
];

for (const [label, response, message] of downloadFailure) {
  test(`${label} preserves the existing binary and removes staging files`, async (t) => {
    const { binDir, dest } = await existingBinary(t);
    const { fetchImpl, calls } = responseSequence([
      [metadataUrl, Response.json(release)], [downloadUrl, response()],
    ]);
    await assert.rejects(install(tag, { platform: 'linux', arch: 'x64', binDir, fetchImpl }), message);
    assert.equal(calls(), 2);
    assert.equal(await readFile(dest, 'utf8'), 'existing binary');
    assert.deepEqual(await readdir(binDir), ['vidu-cli']);
  });
}

test('caps asset redirects', async (t) => {
  const { binDir, dest } = await existingBinary(t);
  const { fetchImpl, calls } = responseSequence([
    [metadataUrl, Response.json(release)], [downloadUrl, redirect(cdnUrl)],
    ...Array.from({ length: 3 }, () => [cdnUrl, redirect(cdnUrl)]),
  ]);
  await assert.rejects(install(tag, { platform: 'linux', arch: 'x64', binDir, fetchImpl }), /Too many/);
  assert.equal(calls(), 5);
  assert.equal(await readFile(dest, 'utf8'), 'existing binary');
  assert.deepEqual(await readdir(binDir), ['vidu-cli']);
});

test('requires an explicit version tag and supported target before requesting anything', async () => {
  const fetchImpl = () => assert.fail('unexpected network request');
  for (const badTag of [undefined, 'latest', '1.2.3', 'v1.2.3\n', 'v01.2.3', 'v1.2.3/other', 'v1.2.3%2Fother']) {
    await assert.rejects(install(badTag, { fetchImpl }), /Usage:/);
  }
  await assert.rejects(install(tag, { platform: 'win32', arch: 'arm64', fetchImpl }), /Unsupported platform/);
});
