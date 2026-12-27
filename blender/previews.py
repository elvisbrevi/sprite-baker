"""Refresh the small offline gallery from the CLI's actual output."""

import json
import subprocess
import sys
from pathlib import Path
from shutil import copyfile


def cache(name, folder):
    metadata = json.loads(next(folder.glob("*.json")).read_text())
    metadata["source"]["model"] = f"examples/{name}.glb"
    metadata["source"]["clip"] = metadata["clip"]
    metadata["source"]["padding"] = round(metadata["source"]["padding"], 3)
    metadata["catalog"] = json.loads((folder / "clips.txt").read_text())
    preview = {
        "job": metadata["source"],
        "catalog": metadata["catalog"],
        "times": [cell["source_frame"] for cell in metadata["frames"]],
    }
    Path(f"assets/{name}.json").write_text(json.dumps(preview, indent=2) + "\n")
    copyfile(next(folder.glob("*.png")), f"assets/{name}.png")


if __name__ == "__main__":
    for name, yaw, elevation, size in [
        ("courier", 32, 9, 320),
        ("rover", 38, 22, 256),
        ("fox", 18, 6, 256),
    ]:
        folder = Path("output") / f"preview-{name}"
        folder.mkdir(parents=True, exist_ok=True)
        model = f"examples/{name}.glb"
        binary = sys.argv[1]
        with (folder / "clips.txt").open("w") as info:
            subprocess.run([binary, "inspect", model], stdout=info, check=True)
        subprocess.run(
            [
                binary,
                "bake",
                model,
                "--size",
                str(size),
                "--yaw",
                str(yaw),
                "--elevation",
                str(elevation),
                "--columns",
                "4",
                "--out",
                str(folder),
            ],
            check=True,
        )
        cache(name, folder)
