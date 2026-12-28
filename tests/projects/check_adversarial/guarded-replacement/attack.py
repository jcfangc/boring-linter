import os
def publish(src, dst):
    if dst.exists():
        return
    os.replace(src, dst)
