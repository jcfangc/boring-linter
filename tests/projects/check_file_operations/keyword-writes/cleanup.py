import tarfile
from pathlib import Path
def archive(src: Path, dst: Path):
    tarfile.open(name=dst, mode="w", fileobj=None)
    tarfile.open(name=dst, mode="a", fileobj=None)
    tarfile.open(name=dst, mode="w", fileobj=maybe_handle())
    tarfile.open(name=dst, mode="r", fileobj=None)
    src.replace(target=dst)
    src.replace(dst)
    "abc".replace("a", "b")
    tarfile.open(name=dst, mode="x", fileobj=None)
    tarfile.open(dst, "w", None)
    tarfile.open(dst, "a", None)
    tarfile.open(dst, "x", None)
    tarfile.open(dst, "r", None)
    tarfile.open(name=dst, mode="w")
    tarfile.open(name=dst, mode="a")
    tarfile.open(name=dst, mode="x")
    tarfile.open(name=dst, mode="r")
    with open(src, "rb") as stream:
        tarfile.open(dst, "w", stream)
        tarfile.open(name=dst, mode="w", fileobj=stream)
    if dst.exists():
        try:
            src.replace(target=dst)
        except OSError:
            pass
    tarfile.open(dst, "w", get_handle())
    tarfile.open(dst, "w", open(src, "rb"))
    with open(src, "rb") as output:
        output = None
        tarfile.open(dst, "w", output)
