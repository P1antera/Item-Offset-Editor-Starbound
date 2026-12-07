// 物品信息（整件物品）：只编辑 shortdescription、description、rarity 三个顶层字段，itemName 不可编辑。
// 这里只放纯逻辑，界面接线在 main.js，方便用 node --test 单独测试。
export const ITEM_TEXT_FIELDS=["shortdescription","description"];
export const ITEM_FIELDS=[...ITEM_TEXT_FIELDS,"rarity"];
export const RARITIES=["Common","Uncommon","Rare","Legendary"];
const has=(value,key)=>value!=null&&typeof value==="object"&&Object.prototype.hasOwnProperty.call(value,key);
const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);

// 输入框的文字 → 要存进物品的值。原本没有这个键时，清空等于“没动过”（undefined，不产生改动）；
// 原本有值时，清空就是明确保存空字符串 ""。
export function textValue(text,original,field){return text===""&&!has(original,field)?undefined:String(text)}

// 物品当前值 → 输入框里显示的文字。
export function textDisplay(item,field){const v=has(item,field)?item[field]:undefined;return v==null?"":typeof v==="string"?v:JSON.stringify(v)}

const canonical=value=>typeof value==="string"?RARITIES.find(r=>r.toLowerCase()===value.toLowerCase()):undefined;

// 稀有度下拉框的选项和当前选中项。大小写不同的原值（如 "rare"）按不区分大小写选中对应选项，但不改写；
// 不认识的自定义值额外加一项“（当前）”；原本没有 rarity 时提供“（无）”。
// 返回 {options:[{value,kind}], selected}，kind 为 none / standard / custom，显示文字由调用方翻译。
export function rarityChoices(item,original){
  const current=has(item,"rarity")?item.rarity:undefined,base=has(original,"rarity")?original.rarity:undefined,options=[];
  if(current===undefined||base===undefined)options.push({value:"",kind:"none"});
  RARITIES.forEach(value=>options.push({value,kind:"standard"}));
  for(const value of [base,current])if(value!==undefined&&!canonical(value)&&!options.some(o=>o.kind==="custom"&&o.value===String(value)))options.push({value:String(value),kind:"custom"});
  const selected=current===undefined?"":canonical(current)||String(current);
  return{options,selected};
}

// 用户在下拉框里选了某项 → 要存进物品的值。选回与原值只差大小写的那一项时沿用原来的写法，不算改动。
export function rarityValue(choice,original){
  if(choice==="")return undefined;
  const base=has(original,"rarity")?original.rarity:undefined;
  if(typeof base==="string"&&base.toLowerCase()===String(choice).toLowerCase())return base;
  return choice;
}

// 物品信息的改动：直接比较原值，不套默认值，这样“没有这个键”和 "" 始终分得开。
export function collectItemEdits(original,item){
  const edits=[];
  for(const field of ITEM_FIELDS){
    const before=has(original,field)?original[field]:undefined,after=has(item,field)?item[field]:undefined;
    if(!same(before,after))edits.push({path:[field],value:after===undefined?null:after});
  }
  return edits;
}
export const isItemInfoEdit=edit=>edit.path.length===1&&ITEM_FIELDS.includes(edit.path[0]);
