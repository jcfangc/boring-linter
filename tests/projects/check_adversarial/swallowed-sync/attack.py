import contextlib as ctx
from os import fsync as commit
def save(fd):
    with ctx.suppress(OSError):
        commit(fd)
