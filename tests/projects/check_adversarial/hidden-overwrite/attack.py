from builtins import open as stream
from shutil import copy2 as snapshot
def save(p, src):
    mode = "w+b"
    # boring:reason[102] A comment cannot grant permission.
    stream(mode=mode, file=p)
    snapshot(src, p)
