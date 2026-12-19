def forward(value):
    return adapter(value)

class Wrapper:
    def __init__(self, value):
        self.value = value
