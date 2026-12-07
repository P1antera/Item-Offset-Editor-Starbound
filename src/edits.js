// stance 里可编辑的字段及其“没写时”的默认值。手臂帧默认是 undefined：缺少该键和选“使用默认”视为同一个状态。
export const STANCE_DEFAULTS={weaponOffset:[0,0],weaponRotation:0,armRotation:0,frontArmFrame:undefined,backArmFrame:undefined};
const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
// 对比原始 stance 和当前 stance，返回需要写回的改动；值为 null 表示删除该键（保存时删字段，Patch 里是 remove）。
export function stanceFieldEdits(before,after,base=[]){const b0=before||{},a0=after||{},edits=[];for(const [field,fallback] of Object.entries(STANCE_DEFAULTS)){const a=b0[field]===undefined?fallback:b0[field],b=a0[field]===undefined?fallback:a0[field];if(!same(a,b))edits.push({path:[...base,field],value:a0[field]===undefined?null:a0[field]})}return edits}
