from enum import Enum
class State(Enum):
    ready = "ready"
class Parent: pass
match Parent:
    case Enum:
        class Config(Enum):
            mode = "external"
from typing import Final
def handle():
    try:
        raise RuntimeError
    except RuntimeError as Final:
        retries: Final = 14
        return retries
handle()
