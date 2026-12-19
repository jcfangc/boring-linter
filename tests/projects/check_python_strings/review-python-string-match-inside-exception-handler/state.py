def code(state):
    try:
        raise ValueError()
    except ValueError:
        match state:
            case ('ready' | 'queued') as pending:
                return 0
            case 'done':
                return 1
