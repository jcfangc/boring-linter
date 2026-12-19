def dispatch(mode: str) -> None:
    count: int
    match mode:
        case 'copy':
            count = 1
            target = mode
        case _:
            count = 0
            target = mode
    target = mode.upper()
