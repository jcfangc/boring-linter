import os
from pathlib import Path
import shutil

def save(path: Path, other: Path):
    message = "shutil.rmtree(Path(), ignore_errors=True)"
    staging: Path | None = None
    if other.exists():
        with path.open("xb") as out:
            out.write(b"new")
    with open(path, "r") as src:
        return src.read()
