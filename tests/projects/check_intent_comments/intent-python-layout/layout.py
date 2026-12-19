def run():
    if ready:
        # Explain the format for the first request.
        text = """begin

end"""
        send(text)

        finish()
    else:
        recover()
