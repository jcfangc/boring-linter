async def inspect(stream):
    async for item in stream:
        if item: continue
        elif item is None: break
        else: return
    while stream:
        break
    match stream:
        case None: return
        case _: pass
    return [x for x in stream if x]
