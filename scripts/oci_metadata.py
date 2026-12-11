"""Record a digest reference from Buildx and append it to GitHub Actions output."""

import json
import os
import re
import sys
from pathlib import Path


def main() -> None:
    metadata: object = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))
    if not isinstance(metadata, dict):
        raise ValueError("expected a Buildx metadata object")
    digest: object = metadata.get("containerimage.digest")
    if not isinstance(digest, str) or not re.fullmatch(r"sha256:[0-9a-f]{64}", digest):
        raise ValueError("Buildx did not provide an OCI digest")
    reference = f"{os.environ['OCI_IMAGE_NAME']}@{digest}"
    with Path(os.environ["GITHUB_OUTPUT"]).open("a", encoding="utf-8") as output:
        output.write(f"reference={reference}\n")
    with Path(os.environ["GITHUB_STEP_SUMMARY"]).open("a", encoding="utf-8") as summary:
        summary.write(f"Published OCI candidate: `{reference}`\n")


if __name__ == "__main__":
    main()
