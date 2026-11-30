"""Independent byte PEG interpreter; no Rust recognition code or lookup tables.

Rule memoization is exact and per-input. Stateful annotations fail explicitly.
This is a development reference, not a production parser or CLL oracle.
"""
import re

FAIL = -1
TOKEN = re.compile(r"\s+|[A-Za-z_]\w*|\[(?:\\.|[^\]\\])*\]|[()/&!?*+.]")
HEADER = re.compile(r"(?m)^\s*([A-Za-z_]\w*)\s*<-")

class Unsupported(Exception):
    pass

def byte_class(token):
    raw = token[1:-1]
    values = []
    i = 0
    while i < len(raw):
        c = raw[i]
        i += 1
        if c == "\\":
            c = raw[i]
            i += 1
            if c == "u":
                c = chr(int(raw[i:i+4], 16))
                i += 4
            elif c in "tnr":
                c = {"t": "\t", "n": "\n", "r": "\r"}[c]
            else:
                raise ValueError(f"unsupported class escape: {token}")
        elif c in "-^":
            raise ValueError(f"unsupported class syntax: {token}")
        if ord(c) > 255:
            raise ValueError(f"non-byte class: {token}")
        values.append(ord(c))
    return frozenset(values)

def tokenize(source):
    tokens = []
    pos = 0
    while pos < len(source):
        match = TOKEN.match(source, pos)
        if not match:
            raise ValueError(f"unsupported PEG syntax near {source[pos:pos+50]!r}")
        token = match.group()
        if not token.isspace():
            tokens.append(token)
        pos = match.end()
    return tokens

class Expression:
    def __init__(self, source):
        self.tokens = tokenize(source)
        self.i = 0

    def peek(self):
        return self.tokens[self.i] if self.i < len(self.tokens) else None

    def take(self):
        token = self.peek()
        if token is None:
            raise ValueError("unexpected end of expression")
        self.i += 1
        return token

    def choice(self):
        nodes = [self.sequence()]
        while self.peek() == "/":
            self.take()
            nodes.append(self.sequence())
        return nodes[0] if len(nodes) == 1 else ("choice", tuple(nodes))

    def sequence(self):
        nodes = []
        while self.peek() not in (None, ")", "/"):
            nodes.append(self.prefix())
        if not nodes:
            raise ValueError("empty PEG sequence")
        return nodes[0] if len(nodes) == 1 else ("seq", tuple(nodes))

    def prefix(self):
        token = self.peek()
        if token in ("&", "!"):
            return (self.take(), self.prefix())
        token = self.take()
        if token == "(":
            node = self.choice()
            if self.take() != ")":
                raise ValueError("missing closing parenthesis")
        elif token.startswith("["):
            node = ("class", byte_class(token))
        elif token == ".":
            node = ("any", None)
        elif re.fullmatch(r"[A-Za-z_]\w*", token):
            node = ("ref", token)
        else:
            raise ValueError(f"unexpected token {token}")
        if self.peek() in ("?", "*", "+"):
            node = (self.take(), node)
        return node

    def parse(self):
        node = self.choice()
        if self.peek() is not None:
            raise ValueError(f"trailing PEG token: {self.peek()}")
        return node

def refs(node):
    kind, data = node
    if kind == "ref":
        yield data
    elif kind in ("seq", "choice"):
        for child in data:
            yield from refs(child)
    elif kind in ("!", "&", "*", "+", "?"):
        yield from refs(data)

class Grammar:
    def __init__(self, source):
        self.annotated = set()
        for line in source.splitlines():
            if "#:" in line and not line.lstrip().startswith("#"):
                name = HEADER.match(line)
                if not name:
                    raise ValueError(f"unsupported annotation: {line}")
                self.annotated.add(name.group(1))
        clean = "\n".join(line.split("#", 1)[0] for line in source.splitlines()).replace(";", "\n")
        headers = list(HEADER.finditer(clean))
        if not headers or clean[:headers[0].start()].strip():
            raise ValueError("missing rule header")
        self.rules = {}
        for i, match in enumerate(headers):
            name = match.group(1)
            end = headers[i+1].start() if i+1 < len(headers) else len(clean)
            if name in self.rules:
                raise ValueError(f"duplicate rule {name}")
            self.rules[name] = Expression(clean[match.end():end]).parse()
        missing = {r for node in self.rules.values() for r in refs(node)} - self.rules.keys()
        if missing:
            raise ValueError(f"undefined rules: {sorted(missing)}")

    def parser(self, value):
        return Parser(self, value)

class Parser:
    def __init__(self, grammar, value):
        self.grammar = grammar
        self.value = value
        self.memo = {}
        self.active = set()

    def rule(self, name, pos=0):
        if name in self.grammar.annotated:
            raise Unsupported(f"stateful PEG annotation: {name}")
        key = (name, pos)
        if key in self.memo:
            return self.memo[key]
        if key in self.active:
            raise Unsupported(f"left recursion: {name}@{pos}")
        self.active.add(key)
        try:
            result = self.eval(self.grammar.rules[name], pos)
            self.memo[key] = result
            return result
        finally:
            self.active.remove(key)

    def eval(self, node, pos):
        kind, data = node
        if kind == "ref":
            return self.rule(data, pos)
        if kind == "class":
            return pos+1 if pos < len(self.value) and self.value[pos] in data else FAIL
        if kind == "any":
            return pos+1 if pos < len(self.value) else FAIL
        if kind == "seq":
            for child in data:
                pos = self.eval(child, pos)
                if pos == FAIL:
                    return FAIL
            return pos
        if kind == "choice":
            for child in data:
                end = self.eval(child, pos)
                if end != FAIL:
                    return end
            return FAIL
        if kind == "&":
            return pos if self.eval(data, pos) != FAIL else FAIL
        if kind == "!":
            return pos if self.eval(data, pos) == FAIL else FAIL
        if kind == "?":
            end = self.eval(data, pos)
            return pos if end == FAIL else end
        if kind in ("*", "+"):
            count = 0
            while True:
                end = self.eval(data, pos)
                if end == FAIL:
                    return pos if count or kind == "*" else FAIL
                if end <= pos:
                    raise Unsupported("non-progressing PEG repetition")
                count += 1
                pos = end
        raise AssertionError(kind)

def lexical_rules(grammar):
    result = []
    for name, node in grammar.rules.items():
        if not re.fullmatch(r"[A-Z][A-Zh]*", name):
            continue
        first = node[1][0] if node[0] == "choice" else node
        if first[0] == "seq" and first[1][0] == ("&", ("ref", "cmavo")):
            result.append(name)
    return tuple(result)

def lexical_words(grammar):
    # Used only to construct test inputs, never to recognize them.
    words = []
    for name in lexical_rules(grammar):
        node = grammar.rules[name]
        alternatives = node[1] if node[0] == "choice" else (node,)
        for alternative in alternatives:
            spellings = alternative[1][1]
            for spelling in spellings[1] if spellings[0] == "choice" else (spellings,):
                letters = spelling[1] if spelling[0] == "seq" else (spelling,)
                if any(x[0] != "ref" or len(x[1]) != 1 for x in letters):
                    raise ValueError(f"unexpected vocabulary expression {spelling}")
                words.append(("".join(x[1] for x in letters).replace("h", "'").encode(), name))
    return tuple(words)
