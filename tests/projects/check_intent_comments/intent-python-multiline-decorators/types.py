# Register the transport for offline sessions.
@(
    registry.offline
)
class Offline:
    pass

@(
    # Choose the production registry.
    registry.live
)
class Live:
    pass

# Compose the two dispatch matrices.
@(
    left
    @ right
)
class Matrix:
    pass
