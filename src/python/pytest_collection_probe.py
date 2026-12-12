"""Report completed pytest collection and optional Hypothesis test identity."""

import contextlib
import json
import sys
from collections.abc import Generator
from dataclasses import asdict, dataclass

import pytest


@dataclass(frozen=True)
class CollectedTest:
    path: str
    line: int
    node_id: str


@dataclass(frozen=True)
class CollectionReport:
    collected: int
    missing: list[CollectedTest]


class Collection:
    def __init__(self, require_hypothesis: bool) -> None:
        self.require_hypothesis = require_hypothesis
        self.finished = False
        self.report: CollectionReport | None = None

    @pytest.hookimpl
    def pytest_collection_finish(self) -> None:
        self.finished = True

    @pytest.hookimpl(wrapper=True, tryfirst=True)
    def pytest_collection(
        self, session: pytest.Session
    ) -> Generator[None, object, object]:
        # pytest calls collection_finish from a finally block. The wrapper
        # only resumes normally once the collection hook has returned.
        result = yield
        if self.finished and session.testsfailed == 0:
            self.report = CollectionReport(
                len(session.items), self.missing_tests(session)
            )
        return result

    def missing_tests(self, session: pytest.Session) -> list[CollectedTest]:
        if not self.require_hypothesis:
            return []
        from hypothesis import is_hypothesis_test

        missing: list[CollectedTest] = []
        for item in session.items:
            if not is_hypothesis_test(getattr(item, "obj", None)):
                _, line, _ = item.location
                missing.append(
                    CollectedTest(str(item.path), (line or 0) + 1, item.nodeid)
                )
        return missing


def main() -> int:
    collection = Collection(sys.argv[1] == "hypothesis")
    with contextlib.redirect_stdout(sys.stderr):
        result = pytest.main(
            ["--collect-only", "-q", "--", *sys.argv[2:]], plugins=[collection]
        )
    if result in (pytest.ExitCode.OK, pytest.ExitCode.NO_TESTS_COLLECTED):
        json.dump(
            asdict(collection.report) if collection.report is not None else None,
            sys.stdout,
        )
    return int(result)


if __name__ == "__main__":
    sys.exit(main())
