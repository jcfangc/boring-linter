def code(state, ready):
    match state:
        case 'guarded' if ready:
            return 0
        case 'same' | '\x73ame':
            return 1
        case {'tag': 'payload'}:
            return 2
        case 'other':
            return 3
