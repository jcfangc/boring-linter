import builtins
import collections
def build(items, custom):
    empty = tuple()
    materialized = builtins.list(items)
    ordered = builtins.sorted(materialized)
    queue = collections.deque(ordered)
    custom.list(items)
    custom.tuple(items)
    return builtins.tuple(queue)

class vendor:
    tuple = dict

def pair(value: builtins.tuple[int, str], custom: vendor.tuple[int, str]):
    return value
