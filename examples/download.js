import { Tracksy } from "tracksy";
import { fileURLToPath } from "node:url";

const client = new Tracksy();
client.registerDownloader({
  id: "lucida",
  engine: "lucida",
  options: {
    executable: fileURLToPath(new URL("../.tools/bin/lucida", import.meta.url)),
  },
});
client.registerDownloader({ id: "yt-dlp", engine: "yt_dlp" });

const results = await client.search("ászka szét vagyok");
const track = results.items.find(
  (track) => track.title === "szét vagyok" && track.artists.includes("ászka"),
);
if (!track) throw new Error("The requested recording was not found");

console.log(JSON.stringify(client.downloadCandidates(track), null, 2));
const outcome = await client.download(track, {
  directory: fileURLToPath(new URL("../downloads", import.meta.url)),
  format: "original",
  timeoutMs: 60000,
});
console.log(JSON.stringify(outcome, null, 2));
