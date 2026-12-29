from os import open as raw, O_CREAT as CREATE, O_APPEND, O_WRONLY
from pathlib import Path
def log(p):
    # boring:reason[101] This comment cannot authorize creation on append.
    open(p, "a")
    mode = "ab+"
    Path(p).open(mode=mode)
    raw(p, CREATE | O_APPEND | O_WRONLY)
    raw(path=p, flags=CREATE | O_WRONLY)
