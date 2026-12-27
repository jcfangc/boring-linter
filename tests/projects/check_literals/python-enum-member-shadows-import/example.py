from enum import Enum

class Group(Enum):
    Enum = "local"
    class Local(Enum):
        value = 42

class Outer(Enum):
    value = 23
