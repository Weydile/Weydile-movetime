"""Collect notices for the target dependency graph from the locked crates."""
import json
from pathlib import Path
from subprocess import check_output

metadata = json.loads(check_output(["cargo", "metadata", "--locked", "--format-version", "1",
                                    "--filter-platform", "x86_64-pc-windows-msvc"]))
with open("LICENSES.txt", "w", encoding="utf-8") as out:
    for package in metadata["packages"]:
        if not package["source"]:
            continue
        print(package["name"], package["version"], package["license"], package["repository"], file=out)
        root = Path(package["manifest_path"]).parent
        for path in sorted(root.iterdir()):
            if path.name.upper().startswith(("LICENSE", "COPYING", "NOTICE")) and path.is_file():
                print(path.read_text(encoding="utf-8", errors="replace"), file=out)
