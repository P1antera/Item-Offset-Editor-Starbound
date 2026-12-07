import test from "node:test";
import assert from "node:assert/strict";
import {frameOptions} from "../src/frames.js";
import {stanceFieldEdits} from "../src/edits.js";

test("frameOptions lists grid names in order, skipping nulls, then aliases with targets",()=>{
  const frames={frameGrid:{size:[43,43],names:[["rotation",null],["idle.1","idle.2"],[null,"hidden.1"]]},aliases:{idle:"idle.1",hidden:"hidden.1"}};
  assert.deepEqual(frameOptions(frames),{names:["rotation","idle.1","idle.2","hidden.1"],aliases:[{name:"idle",target:"idle.1"},{name:"hidden",target:"hidden.1"}]});
});

test("frameOptions handles frameList tables and missing frames",()=>{
  assert.deepEqual(frameOptions({frameList:{a:[0,0,1,1],b:[1,0,2,1]}}).names,["a","b"]);
  assert.deepEqual(frameOptions(null),{names:[],aliases:[]});
});

test("choosing a frame then going back to default on a stance without the key is not an edit",()=>{
  const before={weaponOffset:[0,0]},after={weaponOffset:[0,0],frontArmFrame:"idle.1",backArmFrame:"hidden.1"};
  assert.equal(stanceFieldEdits(before,after).length,2);
  after.frontArmFrame=undefined;after.backArmFrame=undefined;
  assert.deepEqual(stanceFieldEdits(before,after),[]);
});

test("choosing default on a stance with an explicit frame removes the key",()=>{
  const before={frontArmFrame:"run.2"},after={frontArmFrame:undefined};
  assert.deepEqual(stanceFieldEdits(before,after,["primaryAbility","stances","idle"]),[{path:["primaryAbility","stances","idle","frontArmFrame"],value:null}]);
});
