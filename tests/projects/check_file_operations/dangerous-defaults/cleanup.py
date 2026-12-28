from pathlib import Path as P
from shutil import rmtree as erase
import contextlib
import os

def cleanup(root):
    staging = P()
    other = P(os.getenv("STAGING", ""))
    target = root or P.cwd()
    if staging.exists():
        erase(staging, ignore_errors=True)
    with contextlib.suppress(OSError):
        os.unlink(other)
    with open(target, mode="wb") as stream:
        stream.write(b"data")
    try:
        target.write_text("lost")
    except OSError:
        pass
    os.replace(other, target)
