"""Simulate a language server that stays alive until its input pipe closes."""

import json
import sys
from typing import Final, TypedDict

ENTRY: Final = "__main__"
BAD_HEADER: Final = "Expected a header terminator before the JSON body"
BAD_INITIALIZE: Final = "Expected initialize with cache priming disabled"
BAD_NOTIFICATION: Final = "Expected initialized after the handshake"
HEADER_SEPARATOR: Final = b":"
VALUE_INDEX: Final = 1
END_HEADER: Final = b"\r\n"
PROTOCOL_KEY: Final = "jsonrpc"
PROTOCOL: Final = "2.0"
INITIALIZE: Final = "initialize"
INITIALIZED: Final = "initialized"
STATUS: Final = "experimental/serverStatus"
HEALTHY: Final = "ok"
NOTICE: Final = "log"
COUNT_INDEX: Final = 1
METHOD: Final = "method"
PARAMS: Final = "params"
OPTIONS: Final = "initializationOptions"
PRIMING: Final = "cachePriming"
ENABLED: Final = "enable"
ID: Final = "id"


# Cache priming is disabled to keep pre-commit indexing lightweight.
class CacheSettings(TypedDict):
    enable: bool


# Inspect the nested cache option without constraining unrelated client settings.
class InitOptions(TypedDict):
    cachePriming: CacheSettings


# A workspace can send additional capabilities beside these options.
class InitParams(TypedDict):
    initializationOptions: InitOptions


class Request(TypedDict, total=False):
    """Fields of the client's handshake inspected by this peer."""

    id: int
    method: str
    params: InitParams


def read() -> Request:
    """Read a single request without consuming bytes from its successor."""
    length: int = int(sys.stdin.buffer.readline().split(HEADER_SEPARATOR)[VALUE_INDEX])
    # Consume the separator even when Python optimizations disable assertions.
    if sys.stdin.buffer.readline() != END_HEADER:
        # An offset body would corrupt all following frames.
        raise ValueError(BAD_HEADER)
    return json.loads(sys.stdin.buffer.read(length))


def write(**message: object) -> None:
    """Send the byte count before the payload and flush immediately."""
    message[PROTOCOL_KEY] = PROTOCOL
    body: bytes = json.dumps(message).encode()
    sys.stdout.buffer.write(f"Content-Length: {len(body)}\r\n\r\n".encode() + body)
    sys.stdout.buffer.flush()


def main() -> None:
    """Stay alive after the handshake so the Rust test can exercise cleanup."""
    request: Request = read()
    # Check that the client sends the lightweight workspace settings before indexing.
    if (
        METHOD not in request
        or PARAMS not in request
        or ID not in request
        or request[METHOD] != INITIALIZE
        or request[PARAMS][OPTIONS][PRIMING][ENABLED] is not False
    ):
        # Reject a malformed session before sending any result.
        raise ValueError(BAD_INITIALIZE)
    # boring:reason[24] The initialize response must carry one result object, empty for this fixture.
    write(id=request[ID], result={})
    # Only acknowledge readiness once the client completes its side of the handshake.
    if read().get(METHOD) != INITIALIZED:
        # A second initialize request indicates a protocol ordering bug.
        raise ValueError(BAD_NOTIFICATION)
    # boring:reason[24] Serialize the two required workspace status fields together in one notification.
    write(method=STATUS, params=dict(quiescent=True, health=HEALTHY))
    # Simulate notifications waiting in the bounded client queue during shutdown.
    for step in range(int(sys.argv[COUNT_INDEX])):
        # Number the notices to make their order observable.
        write(method=NOTICE, params=step)
    # Keep the server alive until the client closes its end or terminates this process.
    sys.stdin.buffer.read()


# Importing the helper during test discovery must not read the runner's stdin.
if __name__ == ENTRY:
    main()
