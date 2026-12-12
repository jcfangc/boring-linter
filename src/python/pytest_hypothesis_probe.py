"""Report collected tests that lack a Hypothesis test object."""

import contextlib
import json
import sys
from dataclasses import asdict, dataclass

import pytest
from hypothesis import is_hypothesis_test


@dataclass(frozen=True)
class CollectedTest:
    path: str
    line: int
    node_id: str


class Collection:
    def __init__(self) -> None:
        self.missing: list[CollectedTest] = []

    @pytest.hookimpl(trylast=True)
    def pytest_collection_finish(self, session: pytest.Session) -> None:
        for item in session.items:
            if is_hypothesis_test(getattr(item, "obj", None)):
                continue
            _, line, _ = item.location
            self.missing.append(
                CollectedTest(str(item.path), (line or 0) + 1, item.nodeid)
            )


def main() -> int:
    collection = Collection()
    with contextlib.redirect_stdout(sys.stderr):
        result = pytest.main(
            ["--collect-only", "-q", "--", *sys.argv[1:]], plugins=[collection]
        )
    if result == pytest.ExitCode.OK:
        json.dump([asdict(test) for test in collection.missing], sys.stdout)
    return int(result)


if __name__ == "__main__":
    sys.exit(main())
