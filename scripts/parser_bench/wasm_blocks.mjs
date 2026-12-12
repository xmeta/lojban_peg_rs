import {readFileSync} from "node:fs";
import {strict as assert} from "node:assert";
const [path] = process.argv.slice(2);
const e = (await WebAssembly.instantiate(readFileSync(path))).instance.exports;
for (const line of readFileSync(0,"utf8").trimEnd().split("\n")) {
    const [ruleText,mode,batchText,hex] = line.split("\t");
    const rule=Number(ruleText), batch=Number(batchText);
    assert.ok(Number.isInteger(rule) && rule>=0 && rule<7);
    assert.ok(Number.isInteger(batch) && batch>=8 && batch<=4096);
    assert.ok(mode==="parse" || mode==="ast");
    assert.match(hex,/^(?:[0-9a-f]{2})*$/);
    const input=Buffer.from(hex,"hex");
    assert.ok(input.length<=e.input_cap());
    new Uint8Array(e.memory.buffer,e.input_ptr(),input.length).set(input);
    const parse=mode==="ast"?e.parse_ast:e.parse;
    const expected=parse(input.length,rule), elapsed=[], individual=[];
    for(let sample=0;sample<10;sample++){
        const start=process.hrtime.bigint();
        for(let i=0;i<batch;i++) assert.equal(parse(input.length,rule),expected);
        if(sample>=3) elapsed.push(Number(process.hrtime.bigint()-start));
    }
    for(let i=0;i<64;i++){
        const start=process.hrtime.bigint();
        assert.equal(parse(input.length,rule),expected);
        individual.push(Number(process.hrtime.bigint()-start));
    }
    console.log(JSON.stringify({elapsed_ns:elapsed,individual_ns:individual,end:expected,error:e.parse_error(),
        max_pos:e.max_pos(),truncated:Boolean(e.ast_truncated()),
        ast:Array.from(new Uint32Array(e.memory.buffer,e.ast_ptr(),e.ast_len())),
        memo_bytes:e.memo_bytes(),memory_bytes:e.memory.buffer.byteLength}));
}
