#!/usr/bin/env python3
"""Run one existing integration-test invocation in the verified OCI image."""

import os
import sys
from pathlib import Path


def main() -> None:
    engine = os.environ.get("BORING_LINTER_OCI_ENGINE", "docker")
    image = os.environ["BORING_LINTER_OCI_IMAGE"]
    fixture = Path.cwd().resolve()
    command = [
        engine,
        "run",
        "--rm",
        "--pull=never",
        "--network=none",
        "--user",
        f"{os.getuid()}:{os.getgid()}",
        "--mount",
        f"type=bind,source={fixture},target=/work,readonly",
        "--workdir",
        "/work",
    ]
    if "GIT_TRACE" in os.environ:
        command.extend(["--env", "GIT_TRACE"])
    command.extend([image, *sys.argv[1:]])
    os.execvp(engine, command)


if __name__ == "__main__":
    main()
