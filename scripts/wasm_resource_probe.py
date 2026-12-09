#!/usr/bin/env python3
"""Development-only instrumentation of a restricted, validated wasm32 module.

Counts dynamically executed original opcodes except else/end delimiters.
Tracks the minimum value assigned to the linker stack pointer; does not
measure the engine's native call stack. Refuses unknown opcode encodings.
Never use the instrumented module for wall-clock or release measurements.
"""
import argparse
from pathlib import Path

HEADER = b"\0asm\x01\0\0\0"


def uleb(n):
    if n < 0:
        raise ValueError("negative uleb")
    out = bytearray()
    while n >= 128:
        out.append((n & 127) | 128)
        n >>= 7
    out.append(n)
    return bytes(out)


class Reader:
    def __init__(self, data):
        self.data = data
        self.pos = 0

    def take(self, n):
        if n < 0 or self.pos + n > len(self.data):
            raise ValueError("truncated Wasm")
        v = self.data[self.pos:self.pos+n]
        self.pos += n
        return v

    def byte(self):
        return self.take(1)[0]

    def leb(self, limit=5, signed=False):
        value = 0
        for i in range(limit):
            b = self.byte()
            value |= (b & 127) << (7*i)
            if b < 128:
                if signed and b & 64:
                    value -= 1 << (7*(i+1))
                return value
        raise ValueError("overlong LEB")

    def done(self):
        return self.pos == len(self.data)


def sections(data):
    r = Reader(data)
    if r.take(8) != HEADER:
        raise ValueError("invalid Wasm header")
    result = []
    seen = set()
    while not r.done():
        k = r.byte()
        payload = r.take(r.leb())
        if k and k in seen:
            raise ValueError("duplicate section")
        seen.add(k)
        result.append((k, payload))
    return result


def assemble(items):
    return HEADER + b"".join(bytes([k]) + uleb(len(v)) + v for k, v in items)


def exports(payload):
    r = Reader(payload)
    out = {}
    for _ in range(r.leb()):
        name = r.take(r.leb()).decode("utf-8")
        kind, idx = r.byte(), r.leb()
        if name in out:
            raise ValueError("duplicate export")
        out[name] = (kind, idx)
    if not r.done():
        raise ValueError("trailing exports")
    return out


def export_bytes(items):
    return uleb(len(items)) + b"".join(
        uleb(len(n.encode())) + n.encode() + bytes([k]) + uleb(i)
        for n, (k, i) in items.items())


def stack_identity(original, witness):
    """Witness is an otherwise-identical linker build exporting __stack_pointer."""
    a, b = dict(sections(original)), dict(sections(witness))
    if 2 in a or 2 in b or 8 in a or 8 in b:
        raise ValueError("imports/start function unsupported")
    if {k: v for k, v in a.items() if k not in (0, 7)} != {
            k: v for k, v in b.items() if k not in (0, 7)}:
        raise ValueError("witness differs beyond exports/custom sections")
    ex = exports(b[7])
    if "__stack_pointer" not in ex or ex.pop("__stack_pointer") != (3, 0) or ex != exports(a[7]):
        raise ValueError("stack pointer export identity not established")
    r = Reader(a[6])
    if r.byte() != 1 or r.take(3) != b"\x7f\x01\x41":
        raise ValueError("expected sole mutable i32 global")
    top = r.leb(signed=True)
    if top <= 0 or r.byte() != 0x0b or not r.done():
        raise ValueError("invalid stack global initializer")
    return top


def instruction(r):
    """Decode one opcode and its immediates, restricted to core Rust output."""
    start = r.pos
    op = r.byte()
    arg = None
    if op in (0x02, 0x03, 0x04):
        r.leb(signed=True)
    elif op in (0x0c, 0x0d, 0x10, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0xd2):
        arg = r.leb()
    elif op == 0x0e:
        for _ in range(r.leb() + 1):
            r.leb()
    elif op == 0x11:
        r.leb()
        r.leb()
    elif op == 0x1c:
        r.take(r.leb())
    elif 0x28 <= op <= 0x3e:
        align = r.leb()
        if align >= 64:
            raise ValueError("multi-memory memarg unsupported")
        r.leb()
    elif op in (0x3f, 0x40):
        if r.leb() != 0:
            raise ValueError("multi-memory unsupported")
    elif op == 0x41:
        r.leb(signed=True)
    elif op == 0x42:
        r.leb(10, signed=True)
    elif op == 0x43:
        r.take(4)
    elif op == 0x44:
        r.take(8)
    elif op == 0xd0:
        r.leb(signed=True)
    elif op == 0xfc:
        sub = r.leb()
        if sub <= 7:
            pass
        elif sub in (8, 10, 12, 14):
            r.leb()
            r.leb()
        elif sub in (9, 11, 13, 15, 16, 17):
            r.leb()
        else:
            raise ValueError(f"unsupported 0xfc subopcode {sub}")
    elif op in (0, 1, 5, 0x0b, 0x0f, 0x1a, 0x1b, 0xd1) or 0x45 <= op <= 0xc4:
        pass
    else:
        raise ValueError(f"unsupported opcode 0x{op:02x} at {start}")
    return op, arg, r.data[start:r.pos]


# Global 0 is linker SP, global 1 is i64 count, global 2 is i32 minimum SP.
COUNT = b"\x23\x01\x42\x01\x7c\x24\x01"
MINIMUM = b"\x23\x00\x23\x02\x49\x04\x40\x23\x00\x24\x02\x0b"


def instrument_code(payload):
    r = Reader(payload)
    n = r.leb()
    out = bytearray(uleb(n))
    for _ in range(n):
        body = Reader(r.take(r.leb()))
        locals_count = body.leb()
        for _ in range(locals_count):
            body.leb()
            if body.byte() not in (0x7f, 0x7e, 0x7d, 0x7c, 0x70, 0x6f):
                raise ValueError("unsupported local type")
        code = bytearray(body.data[:body.pos])
        depth = 1
        while not body.done():
            op, arg, raw = instruction(body)
            if op in (2, 3, 4):
                depth += 1
            if op == 0x0b:
                depth -= 1
            if depth < 0 or (depth == 0 and not body.done()):
                raise ValueError("invalid control depth")
            if op not in (5, 0x0b):
                code += COUNT
            code += raw
            if op == 0x24:
                if arg != 0:
                    raise ValueError("unexpected original global.set")
                code += MINIMUM
        if depth != 0:
            raise ValueError("unclosed body")
        out += uleb(len(code)) + code
    if not r.done():
        raise ValueError("trailing code")
    return bytes(out)


def instrument(original, witness):
    top = stack_identity(original, witness)
    out = []
    for k, payload in sections(original):
        if k == 6:
            # min initialized to same signed i32 constant as linker SP.
            payload = uleb(3) + payload[1:] + b"\x7e\x01\x42\x00\x0b" + payload[1:]
        elif k == 7:
            ex = exports(payload)
            for name, idx in (("probe_sp", 0), ("probe_count", 1), ("probe_min_sp", 2)):
                if name in ex:
                    raise ValueError("probe export collision")
                ex[name] = (3, idx)
            payload = export_bytes(ex)
        elif k == 10:
            payload = instrument_code(payload)
        out.append((k, payload))
    return assemble(out), top


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("original", type=Path)
    p.add_argument("witness", type=Path)
    p.add_argument("output", type=Path)
    args = p.parse_args()
    data, top = instrument(args.original.read_bytes(), args.witness.read_bytes())
    args.output.write_bytes(data)
    print("stack top", top, "instrumented bytes", len(data))


if __name__ == "__main__":
    main()
