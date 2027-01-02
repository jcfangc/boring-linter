import subprocess as sp
from subprocess import run as invoke

sp.run(["true"], check=True)
done = invoke(["true"], check=False)
done.check_returncode()
invoke(["true"], check=False)
if done.returncode:
    pass
invoke(["true"], check=flag)
invoke(["true"], check=1)
sp.run(["true"], check=False).check_returncode()
later = sp.run(["true"], check=False)
print(later)
later.check_returncode()
wrong = invoke(["true"], check=False)
done.check_returncode()
invoke(["true"])
sp.run(["true"], check=True); invoke(["true"], check=False)
other = sp.run(["true"], check=False)
if other.returncode:
    other.check_returncode()

def shadow(invoke: object, sp: object) -> None:
    invoke(["true"], check=False)
    sp.run(["true"], check=False)

def build() -> None:
    result: sp.CompletedProcess[str] = sp.run(
        ["true"], check=False
    )
    result.check_returncode()
