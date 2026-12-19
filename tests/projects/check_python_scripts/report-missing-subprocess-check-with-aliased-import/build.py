from subprocess import run as invoke

invoke(["cargo", "build"], check=True)
invoke(["cargo", "test"])
