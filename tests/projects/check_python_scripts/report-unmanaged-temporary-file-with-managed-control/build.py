from tempfile import TemporaryFile

with TemporaryFile() as managed:
    managed.write(b"managed")

unmanaged = TemporaryFile()
unmanaged.close()
