import os
def save(p):
    with open(file=p, mode="xb") as out:
        out.write(b"os.replace(a,b)")
    return os.open(p, os.O_CREAT | os.O_EXCL | os.O_WRONLY | os.O_TRUNC)

def append_existing(p):
    return os.open(p, os.O_WRONLY | os.O_APPEND)
