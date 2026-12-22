import { Tracksy } from "tracksy";

const client = new Tracksy();
console.time("search");
const results = await client.search("ászka VAULTT");
console.timeEnd("search");

for (const track of results.items) {
  console.log(`${track.artists.join(", ")} — ${track.title}`);
  console.table(track.sources);
}

console.log("Provider failures", results.failures);
