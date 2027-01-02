x = 1  # type: ignore[assignment]
y = 2  # pyright: ignore[reportAssignmentType]
text = "# type: ignore"
"""# pyright: ignore"""
# explain type: ignore and pyright: ignore
# boring:reason[109] The external stub omits the supported runtime protocol.
value = x  # type: ignore
z = x  # pyright: ignore
# type: ignored
# pyright: ignoreSomething
