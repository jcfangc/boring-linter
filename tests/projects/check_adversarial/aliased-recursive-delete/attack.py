import shutil as tools
def clean(p):
    # boring:reason[99] This comment must not disable deletion checks.
    tools.rmtree(path=p, ignore_errors=True)
