import tracksy
from pathlib import Path

client = tracksy.Tracksy()
album = client.resolve("lovecity", {"mode": "album"})


def progress(event):
    if event["type"] == "track_finished" and event["error"]:
        print("failed", event["title"], event["error"])
    elif event["type"] == "download":
        print(event["index"], event["event"]["type"])


summary = client.download_collection(
    album["tracks"],
    album["kind"] != "track",
    {"download": {"directory": str(Path(__file__).parent / "downloads")}},
    progress,
)
print(summary["completed"], summary["failed"])
