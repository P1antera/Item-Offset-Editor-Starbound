import test from "node:test";
import assert from "node:assert/strict";
import {frameRect} from "../src/frames.js";

test("frameList lookups resolve aliases to a non-first frame",()=>{
  const frames={frameList:{first:[0,0,8,8],last:[24,0,32,8]},aliases:{idle:"last"}};
  assert.deepEqual(frameRect(frames,"idle","off",32,8),{x:24,y:0,w:8,h:8});
});

test("frameList fallback names resolve aliases too",()=>{
  const frames={frameList:{first:[0,0,8,8],last:[24,0,32,8]},aliases:{off:"last"}};
  assert.deepEqual(frameRect(frames,"missing","off",32,8),{x:24,y:0,w:8,h:8});
});

test("frameGrid lookups still resolve aliases",()=>{
  const frames={frameGrid:{size:[8,8],names:[["a","b","c"]]},aliases:{idle:"c"}};
  assert.deepEqual(frameRect(frames,"idle","off",24,8),{x:16,y:0,w:8,h:8});
});
