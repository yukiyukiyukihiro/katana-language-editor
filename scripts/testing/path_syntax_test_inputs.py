class UnhashableText(str):
    __hash__ = None
