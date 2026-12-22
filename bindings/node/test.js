import assert from "node:assert/strict";
import { test } from "node:test";
import { Tracksy } from "tracksy";

const client = new Tracksy();

test("native search returns the shared result object", async () => {
  const pending = client.search("Daft Punk", { providers: [] });
  assert.ok(pending instanceof Promise);
  assert.deepEqual(await pending, { items: [], failures: [] });
});

test("rejects malformed search options", async () => {
  for (const limit of [0, 51, -1, 1.5, 256]) {
    await assert.rejects(client.search("Daft Punk", { limit, providers: [] }));
  }
  await assert.rejects(client.search("Daft Punk", { kind: "video" }));
  await assert.rejects(client.search("Daft Punk", { providers: ["unknown"] }));
  await assert.rejects(client.search("Daft Punk", { unexpected: true }));
  await assert.rejects(client.search("", { providers: [] }));
});

test("reports unsupported Spotify album search through provider failures", async () => {
  const result = await client.search("Discovery", {
    kind: "album",
    providers: ["spotify"],
  });
  assert.deepEqual(result.items, []);
  assert.equal(result.failures.length, 1);
  assert.equal(result.failures[0].provider, "spotify");
  assert.match(result.failures[0].message, /album search/);
});

test("validates the client time budget", () => {
  for (const timeoutMs of [0, -1, 1.5, "fast"]) {
    assert.throws(() => new Tracksy({ timeoutMs }));
  }
  assert.ok(new Tracksy({ timeoutMs: 8000 }));
});
