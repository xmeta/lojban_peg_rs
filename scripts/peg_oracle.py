"""Independent byte PEG interpreter; no Rust recognition code or lookup tables.

Rule memoization is exact and per-input. Stateful annotations fail explicitly.
This is a development reference, not a production parser or CLL oracle.
"""
import re
from peg_source import preprocess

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
        clean, annotations = preprocess(source)
        self.annotations = annotations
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

    def parser(self, value, stateful=False):
        return Parser(self, value, stateful)

def zoi_normalize(word):
    """Delimiter comparison key: commas removed, ASCII case folded, h as '."""
    return bytes(b"'"[0] if c in b"hH" else c | 0x20 if 65 <= c <= 90 else c
                 for c in word if c != b","[0])

class Parser:
    """PEG evaluation. With stateful=True the ZOI annotations are evaluated:
    PUSH stores the span consumed by the first element of the rule body's
    sequence, POP-EQ succeeds only if that span equals the top of the stack
    after normalization (and pops it), and PEEK-DIFF adds nothing to its body.
    The stack is threaded through evaluation as an immutable tuple, so ordered
    choice and predicates restore it, and it is part of every memo key.
    """
    def __init__(self, grammar, value, stateful=False):
        self.grammar = grammar
        self.value = value
        self.stateful = stateful
        self.memo = {}
        self.active = set()

    def rule(self, name, pos=0):
        end, _ = self.rule_state(name, pos, ())
        return end

    def rule_state(self, name, pos, stack):
        annotation = self.grammar.annotations.get(name)
        if annotation and not self.stateful:
            raise Unsupported(f"stateful PEG annotation: {name}")
        key = (name, pos, stack)
        if key in self.memo:
            return self.memo[key]
        # Re-entering a rule at the same position is left recursion whatever
        # the stack: a zero-width PUSH could otherwise grow it without bound.
        if (name, pos) in self.active:
            raise Unsupported(f"left recursion: {name}@{pos}")
        self.active.add((name, pos))
        try:
            node = self.grammar.rules[name]
            if annotation in ("PUSH", "POP-EQ"):
                result = self.annotated(annotation, name, node, pos, stack)
            else:
                result = self.eval(node, pos, stack)
            self.memo[key] = result
            return result
        finally:
            self.active.remove((name, pos))

    def annotated(self, annotation, name, node, pos, stack):
        if node[0] != "seq":
            raise Unsupported(f"{annotation} needs a sequence body: {name}")
        first, rest = node[1][0], ("seq", node[1][1:])
        word_end, state = self.eval(first, pos, stack)
        if word_end == FAIL:
            return FAIL, stack
        if state != stack:
            raise Unsupported(f"nested stateful annotation in {name}")
        end, state = self.eval(rest, word_end, stack) if len(node[1]) > 1 else (word_end, stack)
        if end == FAIL:
            return FAIL, stack
        word = zoi_normalize(self.value[pos:word_end])
        if annotation == "PUSH":
            return end, state + (word,)
        if state and state[-1] == word:
            return end, state[:-1]
        return FAIL, stack

    def eval(self, node, pos, stack):
        kind, data = node
        if kind == "ref":
            return self.rule_state(data, pos, stack)
        if kind == "class":
            return (pos+1 if pos < len(self.value) and self.value[pos] in data else FAIL), stack
        if kind == "any":
            return (pos+1 if pos < len(self.value) else FAIL), stack
        if kind == "seq":
            state = stack
            for child in data:
                pos, state = self.eval(child, pos, state)
                if pos == FAIL:
                    return FAIL, stack
            return pos, state
        if kind == "choice":
            for child in data:
                end, state = self.eval(child, pos, stack)
                if end != FAIL:
                    return end, state
            return FAIL, stack
        if kind == "&":
            return (pos if self.eval(data, pos, stack)[0] != FAIL else FAIL), stack
        if kind == "!":
            return (pos if self.eval(data, pos, stack)[0] == FAIL else FAIL), stack
        if kind == "?":
            end, state = self.eval(data, pos, stack)
            return (pos, stack) if end == FAIL else (end, state)
        if kind in ("*", "+"):
            count = 0
            state = stack
            while True:
                end, next_state = self.eval(data, pos, state)
                if end == FAIL:
                    return (pos, state) if count or kind == "*" else (FAIL, stack)
                if end <= pos:
                    raise Unsupported("non-progressing PEG repetition")
                count += 1
                pos, state = end, next_state
        raise AssertionError(kind)

class AstParser(Parser):
    """Stateful parser that also builds AST nodes, independently of Rust.

    Each successful rule in `ast_rules` yields (name, start, end, children);
    rules in `atomic` yield leaves without children. Predicates and the
    bodies of PUSH/POP-EQ rules record nothing, failed alternatives discard
    their nodes, and memo entries keep the nodes with the result.
    `names` gives the node name of rules recorded under another name.
    """
    def __init__(self, grammar, value, ast_rules, atomic, stateful=True, names=None):
        super().__init__(grammar, value, stateful)
        self.ast_rules = ast_rules
        self.atomic = atomic
        self.names = names or {}

    def rule(self, name, pos=0):
        """End position only, as Parser.rule; see ast() for the nodes."""
        return self.rule_state(name, pos, ())[0]

    def ast(self, name, pos=0):
        """(end, nodes) from an empty stack; nodes are () on failure."""
        end, _stack, nodes = self.rule_state(name, pos, ())
        return end, nodes

    def rule_state(self, name, pos, stack):
        annotation = self.grammar.annotations.get(name)
        if annotation and not self.stateful:
            raise Unsupported(f"stateful PEG annotation: {name}")
        key = (name, pos, stack)
        if key in self.memo:
            return self.memo[key]
        if (name, pos) in self.active:
            raise Unsupported(f"left recursion: {name}@{pos}")
        self.active.add((name, pos))
        try:
            node = self.grammar.rules[name]
            if annotation in ("PUSH", "POP-EQ"):
                end, st = self.annotated(annotation, name, node, pos, stack)
                kids = ()
            else:
                end, st, kids = self.eval3(node, pos, stack)
            node_name = self.names.get(name, name)
            if end != FAIL and node_name in self.ast_rules:
                kids = ((node_name, pos, end, () if node_name in self.atomic else kids),)
            result = (end, st, kids if end != FAIL else ())
            self.memo[key] = result
            return result
        finally:
            self.active.remove((name, pos))

    def eval(self, node, pos, stack):  # used by annotated(): no AST inside
        end, st, _ = self.eval3(node, pos, stack)
        return end, st

    def eval3(self, node, pos, stack):
        kind, data = node
        if kind == "ref":
            return self.rule_state(data, pos, stack)
        if kind == "class":
            return (pos+1 if pos < len(self.value) and self.value[pos] in data else FAIL), stack, ()
        if kind == "any":
            return (pos+1 if pos < len(self.value) else FAIL), stack, ()
        if kind == "seq":
            st, kids = stack, ()
            for child in data:
                pos, st, k = self.eval3(child, pos, st)
                if pos == FAIL:
                    return FAIL, stack, ()
                kids += k
            return pos, st, kids
        if kind == "choice":
            for child in data:
                end, st, k = self.eval3(child, pos, stack)
                if end != FAIL:
                    return end, st, k
            return FAIL, stack, ()
        if kind == "&":
            return (pos if self.eval3(data, pos, stack)[0] != FAIL else FAIL), stack, ()
        if kind == "!":
            return (pos if self.eval3(data, pos, stack)[0] == FAIL else FAIL), stack, ()
        if kind == "?":
            end, st, k = self.eval3(data, pos, stack)
            return (pos, stack, ()) if end == FAIL else (end, st, k)
        if kind in ("*", "+"):
            count, st, kids = 0, stack, ()
            while True:
                end, nst, k = self.eval3(data, pos, st)
                if end == FAIL:
                    return (pos, st, kids) if count or kind == "*" else (FAIL, stack, ())
                if end <= pos:
                    raise Unsupported("non-progressing PEG repetition")
                count += 1
                pos, st, kids = end, nst, kids + k
        raise AssertionError(kind)

def ast_atomic_rules(source):
    """Rules named in the grammar's "# AST atomic rules:" comment."""
    match = re.search(r"#\s*AST atomic rules:\s*([^.]*)\.", source)
    if not match:
        raise ValueError("missing AST atomic rules comment")
    return frozenset(name for name in re.split(r"[\s,#]+", match.group(1)) if name)

def ast_events(nodes, ids, out=None):
    """Flatten AST nodes to the Rust layout: (id << 1 | exit, position) pairs."""
    out = [] if out is None else out
    for name, start, end, children in nodes:
        out += [ids[name] << 1, start]
        ast_events(children, ids, out)
        out += [(ids[name] << 1) | 1, end]
    return out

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
