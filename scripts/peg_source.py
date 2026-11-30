"""PEG comments and rule separators are recognized only outside byte classes."""
import re

def preprocess(source):
    out = []
    annotations = {}
    in_class = False
    escaped = False
    line_start = 0
    i = 0
    while i < len(source):
        c = source[i]
        if in_class:
            if c in "\r\n":
                raise ValueError("newline in byte class")
            out.append(c)
            if escaped:
                escaped = False
            elif c == "\\":
                escaped = True
            elif c == "]":
                in_class = False
            i += 1
            continue
        if c == "[":
            in_class = True
        elif c == "#":
            end = source.find("\n", i)
            if end < 0:
                end = len(source)
            comment = source[i:end]
            line = "".join(out[line_start:]).strip()
            if comment.startswith("#:") and line:
                m = re.match(r"^([A-Za-z_]\w*)\s*<-", line)
                if not m:
                    raise ValueError("annotation must follow a rule on the same line")
                name = m.group(1)
                if name in annotations:
                    raise ValueError(f"duplicate annotation: {name}")
                annotations[name] = comment[2:].strip()
                if annotations[name] not in ("PUSH", "PEEK-DIFF", "POP-EQ"):
                    raise ValueError(f"unsupported annotation: {comment}")
            i = end
            continue
        elif c == ";":
            c = "\n"
        out.append(c)
        if c == "\n":
            line_start = len(out)
        i += 1
    if in_class or escaped:
        raise ValueError("unterminated byte class")
    return "".join(out), annotations
