import test from "node:test";
import assert from "node:assert/strict";
import {textValue,textDisplay,rarityChoices,rarityValue,collectItemEdits,isItemInfoEdit} from "../src/iteminfo.js";

const clone=v=>JSON.parse(JSON.stringify(v));
const fixture={itemName:"at_ext_br1",shortdescription:"^orange;Ext BR-1^reset;",description:"第一行\n^yellow;Second line^reset; ★",rarity:"rare",primaryAbility:{stances:{idle:{armRotation:0}}}};

test("opening an item produces no item-level edits",()=>{
  assert.deepEqual(collectItemEdits(fixture,clone(fixture)),[]);
  const {selected}=rarityChoices(fixture,fixture);
  assert.equal(selected,"Rare");
});

test("typing then clearing a field whose key was absent leaves no edit",()=>{
  const original={itemName:"x"},item=clone(original);
  item.shortdescription=textValue("abc",original,"shortdescription");
  assert.equal(collectItemEdits(original,item).length,1);
  item.shortdescription=textValue("",original,"shortdescription");
  assert.deepEqual(collectItemEdits(original,item),[]);
});

test("clearing an existing value saves an empty string",()=>{
  const item=clone(fixture);
  item.description=textValue("",fixture,"description");
  assert.deepEqual(collectItemEdits(fixture,item),[{path:["description"],value:""}]);
});

test("text edits keep Unicode, newlines and color codes verbatim",()=>{
  const item=clone(fixture),text="^cyan;新名字^reset;\nline two ✦";
  item.shortdescription=textValue(text,fixture,"shortdescription");
  assert.deepEqual(collectItemEdits(fixture,item),[{path:["shortdescription"],value:text}]);
  assert.equal(textDisplay(item,"shortdescription"),text);
});

test("lowercase rarity stays untouched until a different value is chosen",()=>{
  const item=clone(fixture);
  item.rarity=rarityValue("Rare",fixture);
  assert.equal(item.rarity,"rare");
  assert.deepEqual(collectItemEdits(fixture,item),[]);
  item.rarity=rarityValue("Legendary",fixture);
  assert.deepEqual(collectItemEdits(fixture,item),[{path:["rarity"],value:"Legendary"}]);
});

test("custom rarity is offered as the current option and preserved",()=>{
  const original={rarity:"Essential"},{options,selected}=rarityChoices(original,original);
  assert.equal(selected,"Essential");
  assert.ok(options.some(o=>o.kind==="custom"&&o.value==="Essential"));
  assert.ok(!options.some(o=>o.kind==="none"));
  assert.equal(rarityValue("Essential",original),"Essential");
});

test("missing rarity offers (none) and choosing it again is no edit",()=>{
  const original={itemName:"x"},item=clone(original);
  assert.equal(rarityChoices(item,original).selected,"");
  item.rarity=rarityValue("Common",original);
  assert.deepEqual(collectItemEdits(original,item),[{path:["rarity"],value:"Common"}]);
  assert.ok(rarityChoices(item,original).options.some(o=>o.kind==="none"));
  item.rarity=rarityValue("",original);
  assert.deepEqual(collectItemEdits(original,item),[]);
});

test("itemName is never emitted and item edits are recognized as item-level",()=>{
  const item=clone(fixture);item.itemName="changed";
  assert.deepEqual(collectItemEdits(fixture,item),[]);
  assert.ok(isItemInfoEdit({path:["rarity"]}));
  assert.ok(!isItemInfoEdit({path:["primaryAbility","stances","idle","rarity"]}));
  assert.ok(!isItemInfoEdit({path:["baseOffset"]}));
});
