#!/usr/bin/env python3
"""Add effective-address tracing to the existing restricted Wasm opcode probe.

All original linear-memory loads/stores and nonempty bulk memory accesses are
observed. Addresses below the linker stack top are conservatively classified
as stack-region accesses; this includes red-zone accesses without global.set.
This is not engine-stack usage or a bound for untested inputs.
"""
from wasm_resource_probe import (Reader, sections, assemble, exports, export_bytes,
                                 stack_identity, instruction, COUNT, MINIMUM, uleb)

TYPES = (0x7f, 0x7e, 0x7d, 0x7c, 0x70, 0x6f)


def sleb32(value):
    if not 0 <= value < 2**32:
        raise ValueError("invalid i32 immediate")
    if value >= 2**31:
        value -= 2**32
    out = bytearray()
    while True:
        b = value & 127
        value >>= 7
        done = (value == 0 and not b & 64) or (value == -1 and b & 64)
        out.append(b if done else b | 128)
        if done:
            return bytes(out)


def local(op, idx):
    return bytes([op]) + uleb(idx)


def const(value):
    return b"\x41" + sleb32(value)


def record(addr, offset=0):
    # No memory side effects. Successful original accesses have an in-range
    # effective address; wrapping invalid accesses trap and yield no report.
    effective = local(0x20, addr) + const(offset) + b"\x6a"
    return effective + b"\x23\x03\x49\x04\x40" + effective + b"\x24\x03\x0b"


def function_params(items):
    r = Reader(items[1])
    counts = []
    for _ in range(r.leb()):
        if r.byte() != 0x60:
            raise ValueError("non-function type")
        n = r.leb()
        if any(t not in TYPES for t in r.take(n)):
            raise ValueError("unsupported param type")
        if any(t not in TYPES for t in r.take(r.leb())):
            raise ValueError("unsupported result type")
        counts.append(n)
    if not r.done():
        raise ValueError("trailing types")
    r = Reader(items[3])
    result = [counts[r.leb()] for _ in range(r.leb())]
    if not r.done():
        raise ValueError("trailing functions")
    return result


def transform_code(payload, params):
    r = Reader(payload)
    n = r.leb()
    if n != len(params):
        raise ValueError("function/body mismatch")
    out = bytearray(uleb(n))
    for p in params:
        body = Reader(r.take(r.leb()))
        groups = body.leb()
        start = body.pos
        locals_total = 0
        for _ in range(groups):
            locals_total += body.leb()
            if body.byte() not in TYPES:
                raise ValueError("unsupported local type")
        # append 3 i32 scratch (address, length/value, source), i64/f32/f64
        addr = p + locals_total
        length, src, i64, f32, f64 = range(addr + 1, addr + 6)
        code = bytearray(uleb(groups + 4) + body.data[start:body.pos]
                         + b"\x03\x7f\x01\x7e\x01\x7d\x01\x7c")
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
            if 0x28 <= op <= 0x3e:
                imm = Reader(raw[1:])
                align, offset = imm.leb(), imm.leb()
                if align >= 64 or not imm.done():
                    raise ValueError("unsupported memory immediate")
                if op <= 0x35:  # loads
                    code += local(0x22, addr) + record(addr, offset)
                else:
                    val = {0x37: i64, 0x38: f32, 0x39: f64,
                           0x3c: i64, 0x3d: i64, 0x3e: i64}.get(op, length)
                    code += local(0x21, val) + local(0x22, addr)
                    code += record(addr, offset) + local(0x20, val)
            elif op == 0xfc:
                imm = Reader(raw[1:])
                sub = imm.leb()
                if sub in (8, 10, 11):  # memory.init/copy/fill
                    indices = [imm.leb() for _ in range(2 if sub in (8, 10) else 1)]
                    if not imm.done() or (sub != 8 and any(indices)) or (sub == 8 and indices[1]):
                        raise ValueError("unsupported bulk memory index")
                    code += local(0x21, length) + local(0x21, src) + local(0x22, addr)
                    code += local(0x20, length) + b"\x04\x40" + record(addr)
                    if sub == 10:
                        code += record(src)
                    code += b"\x0b" + local(0x20, src) + local(0x20, length)
            code += raw
            if op == 0x24:
                if arg != 0:
                    raise ValueError("unexpected global.set")
                code += MINIMUM
        if depth != 0:
            raise ValueError("unclosed body")
        out += uleb(len(code)) + code
    if not r.done():
        raise ValueError("trailing code")
    return bytes(out)


def instrument_access(original, witness):
    top = stack_identity(original, witness)
    items = sections(original)
    params = function_params(dict(items))
    out = []
    for k, payload in items:
        if k == 6:
            payload = uleb(4) + payload[1:] + b"\x7e\x01\x42\x00\x0b" + payload[1:]*2
        elif k == 7:
            ex = exports(payload)
            for name, idx in (("probe_sp", 0), ("probe_count", 1),
                              ("probe_min_sp", 2), ("probe_min_access", 3)):
                if name in ex:
                    raise ValueError("probe export collision")
                ex[name] = (3, idx)
            payload = export_bytes(ex)
        elif k == 10:
            payload = transform_code(payload, params)
        out.append((k, payload))
    return assemble(out), top
