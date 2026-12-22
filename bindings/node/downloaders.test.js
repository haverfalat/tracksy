import assert from "node:assert/strict";
import { test } from "node:test";
import { mkdtemp, copyFile, chmod, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { Tracksy } from "tracksy";

const source = { provider: "soundcloud", id: "test", url: "https://soundcloud.com/artist/test" };
const track = {
  kind: "track", title: "Test", artists: ["Artist"], album: null,
  duration_ms: null, isrc: null, artwork_url: null, sources: [source],
};

test("registers native downloaders and exposes compatible sources", () => {
  const client = new Tracksy();
  assert.ok(client.metadataProviders().includes("spotify"));
  client.registerDownloader({ id: "lucida", engine: "lucida" });
  client.registerDownloader({ id: "yt", engine: "yt_dlp", sources: ["soundcloud"] });
  assert.equal(client.downloaders().length, 2);
  assert.deepEqual(client.downloadCandidates(track, { format: "original" }).map((candidate) => candidate.downloader), ["lucida", "yt"]);
  assert.deepEqual(client.downloadCandidates(track, { format: "mp3" }).map((candidate) => candidate.downloader), ["yt"]);
  assert.deepEqual(client.downloadCandidates(track).map((candidate) => candidate.downloader), ["yt"]);
  assert.throws(() => client.registerDownloader({ id: "yt", engine: "yt_dlp" }));
  assert.throws(() => client.registerDownloader({ id: "bad", engine: "lucida", sources: ["deezer"] }));
});

test("rejects invalid download requests before executing anything", async () => {
  const client = new Tracksy();
  client.registerDownloader({ id: "yt", engine: "yt_dlp" });
  await assert.rejects(client.downloadSource(source, { timeoutMs: 0 }));
  await assert.rejects(client.downloadSource(source, { format: "original", bitrateKbps: 320 }));
  await assert.rejects(client.downloadSource({ ...source, url: "file:///etc/passwd" }));
  await assert.rejects(client.download({ ...track, kind: "album" }));
});

test("native async download publishes the backend's output", { skip: process.platform === "win32" }, async () => {
  const root = await mkdtemp(join(tmpdir(), "tracksy-node-download-"));
  try {
    const executable = join(root, "backend.sh");
    await copyFile(new URL("../../tests/fixtures/downloaders/success.sh", import.meta.url), executable);
    await chmod(executable, 0o700);
    const client = new Tracksy();
    client.registerDownloader({ id: "yt", engine: "yt_dlp", options: { executable } });
    const outcome = await client.download(track, { directory: join(root, "output"), format: "mp3", bitrateKbps: 320 });
    assert.deepEqual(outcome.failures, []);
    assert.equal(outcome.download.downloader, "yt");
    assert.equal(outcome.download.files[0].extension, "mp3");
    assert.match(await readFile(outcome.download.files[0].path, "utf8"), /test audio fixture/);
  } finally {
    await rm(root, { recursive: true, force: true });
  }
});
