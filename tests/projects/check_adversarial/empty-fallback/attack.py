from pathlib import Path as Target
import os
def clean():
    return Target(os.environ.get("DEST", "")).unlink()
