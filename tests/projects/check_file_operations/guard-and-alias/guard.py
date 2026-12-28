from os import open as raw_open, O_TRUNC, O_WRONLY
from contextlib import suppress
import os

def publish(path, other):
    if path.exists():
        return
    raw_open(path, O_WRONLY | O_TRUNC)
    with suppress(ValueError):
        os.remove(other)
    with suppress(PermissionError):
        os.remove(other)
    if other.is_file():
        # boring:reason[105] Only the disposable fixture owns this path.
        os.replace(path, other)
    with open(path, "xb") as out:
        out.flush()
