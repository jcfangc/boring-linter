Base = object
if False:
    from enum import Enum as Base
else:
    class Plain(Base):
        timeout = 42
if condition:
    from enum import Enum as Choice
    class Genuine(Choice):
        ready = 43
else:
    class Regular(Choice):
        size = 44
class Later(Choice):
    delay = 45
if condition:
    import enum as prefix
else:
    import enum as prefix
class Valid(prefix.Enum):
    present = 46
if False:
    import enum as unrelated
class Normal(unrelated.Enum):
    weight = 47
