import {frameRect,frameOptions} from "./frames.js";
import {stanceFieldEdits,STANCE_DEFAULTS} from "./edits.js";
import {ITEM_TEXT_FIELDS,textValue,textDisplay,rarityChoices,rarityValue,collectItemEdits,isItemInfoEdit} from "./iteminfo.js";
const invoke=window.__TAURI__&&window.__TAURI__.core&&window.__TAURI__.core.invoke;
const $=id=>document.getElementById(id),fields=["offsetX","offsetY","weaponRotation","armRotation","frontArmFrame","backArmFrame"],baseFields=["baseOffsetX","baseOffsetY"];
let item,currentPath,facing=1,aim=0,assets={},generatedWeapon=null,itemPartOffset=[0,0],itemPartName="middle",itemPartOffsetSource="baseOffset",itemFrame="",itemAnimationFile="",humanoidConfig={};
let original=null,loadedPath="",stancePaths=[],initialPart={offset:[0,0],source:"animationCustom",name:"middle"},saving=false,itemGeneration=0,saveState={key:"saveHint",values:{},state:""};
const canvas=$("scene"),ctx=canvas.getContext("2d"),scene={width:760,height:620};
// Starbound 贴图坐标为 8 px / 世界单位，因此 0.125 单位恰为 1 个游戏像素。
// 预览将每个贴图像素放大 4 倍，所以 1 单位在画布上是 8 * 4 = 32 像素。
// 画布配色取自 style.css 的 CSS 变量，换主题时只改 CSS 即可。
function themeColor(name,fallback){return getComputedStyle(document.documentElement).getPropertyValue(name).trim()||fallback}
const PoseModel={scale:4,unitPixels:32,armBase:{x:0,y:0},handReach:12};

const messages={
  "zh-CN":{language:"语言",root:"Starbound 根目录",activeitem:"ActiveItem 文件",browse:"浏览…",character:"角色",humanTemplate:"人类模板",stance:"姿势（Stance）",baseOffsetX:"baseOffset X（0.125 = 1 游戏像素）",baseOffsetY:"baseOffset Y（0.125 = 1 游戏像素）",weaponOffsetX:"weaponOffset X（0.125 = 1 游戏像素）",weaponOffsetY:"weaponOffset Y（0.125 = 1 游戏像素）",weaponRotation:"weaponRotation°",armRotation:"armRotation°",frontArmFrame:"前臂帧",backArmFrame:"后臂帧",showGuides:"显示锚点与瞄准线",baseLoading:"贴图基础偏移：读取中…",flip:"切换左右朝向",canvasLabel:"持物姿势预览",canvasHelp:"在画布任意处拖动可修改瞄准角",legendAim:"瞄准方向",legendHand:"手部锚点",subtitle:"ActiveItem 持物姿势预览",sectionFiles:"文件",sectionPose:"角色与姿势",sectionOffset:"偏移",sectionRotation:"旋转与手臂帧",unitHint:"0.125 = 1 游戏像素",previewTitle:"预览",itemPlaceholder:"C:\\...\\weapon.activeitem",statusInit:"正在初始化…",selectItem:"请选择 ActiveItem 文件",rootSelected:"已选择 Starbound 根目录",loaded:"已加载 {count} 个 stance；{kind}",randomTemplate:"随机模板已组合",fixedTemplate:"固定模板已加载",baseInfo:"贴图基础偏移来源：{source}；预览值：[{value}]",bodyOrigin:"身体原点",sectionSave:"保存",unsaved:"有未保存的改动",saveItem:"写回原文件",exportPatch:"导出 Patch…",saveHint:"写回会保留注释和格式；需要的话可在确认时勾选生成 .bak 备份；原版或别人的物品请导出 Patch 放进自己的 Mod。",saved:"已写回 {count} 处改动。",savedBackup:"已写回 {count} 处改动，原始文件备份在 {backup}",exported:"已导出 {count} 条 Patch 操作：{file}。把它放到你 Mod 里的 {asset} 就会生效。",exportedNoPath:"已导出 {count} 条 Patch 操作：{file}。放到你 Mod 里与原物品相同的相对路径下就会生效。"},
  en:{language:"Language",root:"Starbound Root Directory",activeitem:"ActiveItem File",browse:"Browse…",character:"Character",humanTemplate:"Human Template",stance:"Stance",baseOffsetX:"baseOffset X (0.125 = 1 game pixel)",baseOffsetY:"baseOffset Y (0.125 = 1 game pixel)",weaponOffsetX:"weaponOffset X (0.125 = 1 game pixel)",weaponOffsetY:"weaponOffset Y (0.125 = 1 game pixel)",weaponRotation:"weaponRotation°",armRotation:"armRotation°",frontArmFrame:"Front arm frame",backArmFrame:"Back arm frame",showGuides:"Show anchors and aim line",baseLoading:"Sprite base offset: loading…",flip:"Flip facing",canvasLabel:"Held-item pose preview",canvasHelp:"Drag anywhere on the canvas to change the aim angle",legendAim:"Aim direction",legendHand:"Hand anchor",subtitle:"ActiveItem holding-pose preview",sectionFiles:"Files",sectionPose:"Character & stance",sectionOffset:"Offsets",sectionRotation:"Rotation & arm frames",unitHint:"0.125 = 1 game pixel",previewTitle:"Preview",itemPlaceholder:"C:\\...\\weapon.activeitem",statusInit:"Initializing…",selectItem:"Choose an ActiveItem file",rootSelected:"Starbound root selected",loaded:"Loaded {count} stance(s); {kind}",randomTemplate:"random template assembled",fixedTemplate:"fixed template loaded",baseInfo:"Sprite base-offset source: {source}; preview: [{value}]",bodyOrigin:"Body origin",sectionSave:"Save",unsaved:"Unsaved changes",saveItem:"Save to file",exportPatch:"Export patch…",saveHint:"Saving keeps comments and formatting; tick the backup option when confirming to keep a .bak copy. For vanilla or other people's items, export a patch into your own mod.",saved:"Saved {count} change(s).",savedBackup:"Saved {count} change(s). Original backed up to {backup}",exported:"Exported {count} patch operation(s) to {file}. Put it at {asset} in your mod.",exportedNoPath:"Exported {count} patch operation(s) to {file}. Put it in your mod at the same relative path as the original item."}
};
Object.assign(messages["zh-CN"],{dropHint:"也可以把 .activeitem 文件拖进窗口",dropTitle:"松开即可导入",dropDetail:".activeitem 文件 → 加载物品；Starbound 根目录（含 assets/packed）→ 设为根目录",dropInvalid:"这里只认 .activeitem 文件或 Starbound 根目录",dropNotRoot:"这个文件夹里找不到 assets/packed，不是 Starbound 根目录；已保留原来的路径",dropRejected:"没有可导入的内容：请拖入 .activeitem 文件，或 Starbound 根目录文件夹"});
Object.assign(messages.en,{dropHint:"You can also drag an .activeitem file into the window",dropTitle:"Drop to import",dropDetail:".activeitem file → load the item; Starbound root (with assets/packed) → use as root",dropInvalid:"Only .activeitem files or the Starbound root can be dropped",dropNotRoot:"No assets/packed in that folder, so it isn't a Starbound root; kept the previous path",dropRejected:"Nothing to import: drop an .activeitem file or the Starbound root folder"});
Object.assign(messages["zh-CN"],{avian:"鸟人（Avian）",apex:"猿人（Apex）",floran:"叶族（Floran）",glitch:"机器人（Glitch）",hylotl:"鱼人（Hylotl）"});
Object.assign(messages.en,{avian:"Avian",apex:"Apex",floran:"Floran",glitch:"Glitch",hylotl:"Hylotl"});
Object.assign(messages["zh-CN"],{undo:"撤销",redo:"重做",undoTitle:"撤销（Ctrl+Z）",redoTitle:"重做（Ctrl+Y / Ctrl+Shift+Z）",undone:"已撤销一步 · {stance}",redone:"已重做一步 · {stance}",noValue:"（无）",itemWide:"物品贴图（整件物品）",confirmTitle:"确认写回原文件？",confirmCount:"将改写以下 {count} 处数值：",confirmVanilla:"注意：这是游戏原版资源文件。直接改写会影响所有存档，游戏更新时也可能被覆盖，更推荐导出 Patch。",confirmOk:"确认写回",confirmCancel:"取消",saveCancelled:"已取消写回，文件没有改动。",confirmBackup:"同时生成 .bak 备份（保留本次写回前的文件；已有 .bak 时不覆盖）",saveItemChanged:"确认期间已切换到别的物品，这次写回已取消，没有改动任何文件。",savedBackupKept:"已写回 {count} 处改动。已有备份 {backup}，保留了最早的那份，没有覆盖。"});
Object.assign(messages["zh-CN"],{useDefault:"使用默认",customFrame:"{name}（自定义）",aliasFrames:"别名"});
Object.assign(messages.en,{useDefault:"Use default",customFrame:"{name} (custom)",aliasFrames:"Aliases"});
Object.assign(messages["zh-CN"],{sectionItemInfo:"物品信息",shortdescription:"显示名称（shortdescription）",description:"描述（description）",rarity:"稀有度（rarity）",itemInfoHint:"作用于整件物品，切换姿势不影响；支持 ^yellow; 这类颜色代码。",itemIdLabel:"物品 ID（itemName，不可编辑）：{id}",itemInfoWide:"物品信息（整件物品）",rarityNone:"（无）",rarityCurrent:"{value}（当前）",rarityCommon:"Common · 普通",rarityUncommon:"Uncommon · 罕见",rarityRare:"Rare · 稀有",rarityLegendary:"Legendary · 传说"});
Object.assign(messages.en,{sectionItemInfo:"Item information",shortdescription:"Display name (shortdescription)",description:"Description (description)",rarity:"Rarity (rarity)",itemInfoHint:"Applies to the whole item, not per stance. Color codes such as ^yellow; are kept.",itemIdLabel:"Item ID (itemName, not editable): {id}",itemInfoWide:"Item information (whole item)",rarityNone:"(none)",rarityCurrent:"{value} (current)",rarityCommon:"Common",rarityUncommon:"Uncommon",rarityRare:"Rare",rarityLegendary:"Legendary"});
Object.assign(messages["zh-CN"],{sourcePart:"部件 {part}",sourceNone:"未声明（按 0 处理）"});
Object.assign(messages.en,{sourcePart:"part {part}",sourceNone:"not declared (treated as 0)"});
Object.assign(messages.en,{undo:"Undo",redo:"Redo",undoTitle:"Undo (Ctrl+Z)",redoTitle:"Redo (Ctrl+Y / Ctrl+Shift+Z)",undone:"Undid one step · {stance}",redone:"Redid one step · {stance}",noValue:"(none)",itemWide:"Item sprite (whole item)",confirmTitle:"Write changes to the original file?",confirmCount:"These {count} value(s) will be rewritten:",confirmVanilla:"Heads up: this is a vanilla asset file. Editing it affects every save and a game update may overwrite it, so exporting a patch is recommended.",confirmOk:"Save to file",confirmCancel:"Cancel",saveCancelled:"Save cancelled. The file was not changed.",confirmBackup:"Also make a .bak backup (the file as it is before this save; an existing .bak is kept)",saveItemChanged:"Another item was loaded while confirming, so this save was cancelled and no file was changed.",savedBackupKept:"Saved {count} change(s). A backup already exists at {backup}; kept that original and did not overwrite it."});
let uiLanguage=(()=>{try{return localStorage.getItem("itemPoseEditor.language")==="en"?"en":"zh-CN"}catch(_){return"zh-CN"}})(),statusState={key:"statusInit",values:{},error:false};
function t(key,values={}){return(messages[uiLanguage][key]||messages["zh-CN"][key]||key).replace(/\{(\w+)\}/g,(_,name)=>String(values[name]===undefined?"":values[name]))}
// 偏移来源如实显示：baseOffset、物品自己的 animationCustom、引用的 .animation 文件，或者哪里都没声明。
function offsetSourceLabel(){if(itemPartOffsetSource==="baseOffset")return"baseOffset";const part=t("sourcePart",{part:itemPartName});if(itemPartOffsetSource==="animationCustom")return"animationCustom · "+part;if(itemPartOffsetSource==="animation")return(itemAnimationFile||".animation")+" · "+part;return t("sourceNone")+" · "+part}
function setBaseInfo(){ $("baseInfo").textContent=t("baseInfo",{source:offsetSourceLabel(),value:itemPartOffset.join(", ")}) }
function statusKey(key,values={},error=false){statusState={key,values,error};status(t(key,values),error,true)}
function applyLanguage(){document.documentElement.lang=uiLanguage;document.title="Starbound Item Pose Editor";document.querySelectorAll("[data-i18n]").forEach(node=>node.textContent=t(node.dataset.i18n));document.querySelectorAll("[data-i18n-placeholder]").forEach(node=>node.placeholder=t(node.dataset.i18nPlaceholder));document.querySelectorAll("[data-i18n-title]").forEach(node=>node.title=t(node.dataset.i18nTitle));document.querySelectorAll("[data-i18n-aria]").forEach(node=>node.setAttribute("aria-label",t(node.dataset.i18nAria)));$("language").value=uiLanguage;if(statusState.key)status(t(statusState.key,statusState.values),statusState.error,true);if(item)setBaseInfo();fillArmFrames();populateItemInfo();renderSaveInfo();render()}

function status(message,error=false,preserveState=false){if(!preserveState)statusState={key:null,values:{},error};$("status").textContent=message;$("statusPill").dataset.state=error?"error":statusState.key==="loaded"?"ok":statusState.key==="statusInit"?"busy":"idle"}
function syncCanvas(){const rect=canvas.getBoundingClientRect(),dpr=window.devicePixelRatio||1;scene.width=rect.width;scene.height=rect.height;const width=Math.round(scene.width*dpr),height=Math.round(scene.height*dpr);if(canvas.width!==width||canvas.height!==height){canvas.width=width;canvas.height=height}ctx.setTransform(dpr,0,0,dpr,0,0);ctx.imageSmoothingEnabled=false}
function stance(){return currentPath?currentPath.split(".").reduce((v,k)=>v&&v[k],item)||{}:{}}
function populate(){const s=stance(),o=s.weaponOffset||[0,0];$("baseOffsetX").value=itemPartOffset[0]||0;$("baseOffsetY").value=itemPartOffset[1]||0;$("offsetX").value=o[0];$("offsetY").value=o[1];$("weaponRotation").value=s.weaponRotation||0;$("armRotation").value=s.armRotation||0;fillArmFrames(s);populateItemInfo();render()}
// 手臂帧改成下拉框：选项来自当前角色的 frontarm/backarm .frames（含别名）。空值 = “使用默认”，即不写该字段。
// 姿势里已有、但当前表里没有的帧名作为“（自定义）”选项保留，打开物品不会改动它。
function fillArmFrame(id,sprite,value){const select=$(id),{names,aliases}=frameOptions(sprite&&sprite.frames);select.innerHTML="";select.add(new Option(t("useDefault"),""));const known=new Set([...names,...aliases.map(a=>a.name)]);if(value&&!known.has(value))select.add(new Option(t("customFrame",{name:value}),value));names.forEach(n=>select.add(new Option(n,n)));if(aliases.length){const group=document.createElement("optgroup");group.label=t("aliasFrames");aliases.forEach(a=>group.appendChild(new Option(a.target&&a.target!==a.name?a.name+" → "+a.target:a.name,a.name)));select.appendChild(group)}select.value=value||""}
function fillArmFrames(s=stance()){fillArmFrame("frontArmFrame",assets.frontArm,s.frontArmFrame);fillArmFrame("backArmFrame",assets.backArm,s.backArmFrame)}
function update(){History.touch();const s=stance();s.weaponOffset=[Number($("offsetX").value)||0,Number($("offsetY").value)||0];s.weaponRotation=Number($("weaponRotation").value)||0;s.armRotation=Number($("armRotation").value)||0;s.frontArmFrame=$("frontArmFrame").value||undefined;s.backArmFrame=$("backArmFrame").value||undefined;refreshDirty();render()}
// 物品信息作用于整件物品：值跟着物品走，切换姿势不会变。
function populateItemInfo(){ITEM_TEXT_FIELDS.forEach(field=>{const node=$(field),text=textDisplay(item,field);if(node.value!==text)node.value=text});const select=$("rarity"),{options,selected}=rarityChoices(item,original);select.innerHTML="";for(const o of options)select.add(new Option(o.kind==="none"?t("rarityNone"):o.kind==="custom"?t("rarityCurrent",{value:o.value}):t("rarity"+o.value),o.value));select.value=selected;const id=item&&item.itemName;$("itemIdInfo").textContent=item?t("itemIdLabel",{id:id==null?t("noValue"):String(id)}):""}
function updateItemText(e){if(!item)return;History.touch();const field=e.target.id;item[field]=textValue(e.target.value,original,field);refreshDirty()}
// 稀有度只在用户真的选了一项时才写入；打开物品时不会把 "rare" 之类的写法规范化。
function updateRarity(){if(!item)return;History.touch();item.rarity=rarityValue($("rarity").value,original);History.close();populateItemInfo();refreshDirty()}
function nestedPartProperties(){item.animationCustom=item.animationCustom||{};item.animationCustom.animatedParts=item.animationCustom.animatedParts||{};item.animationCustom.animatedParts.parts=item.animationCustom.animatedParts.parts||{};const part=item.animationCustom.animatedParts.parts[itemPartName]=item.animationCustom.animatedParts.parts[itemPartName]||{};return part.properties=part.properties||{}}
function updateBase(){History.touch();itemPartOffset=[Number($("baseOffsetX").value)||0,Number($("baseOffsetY").value)||0];if(itemPartOffsetSource==="baseOffset")item.baseOffset=[...itemPartOffset];else {nestedPartProperties().offset=[...itemPartOffset];itemPartOffsetSource="animationCustom"}if(generatedWeapon)generatedWeapon.baseOffset=[...itemPartOffset];setBaseInfo();refreshDirty();render()}
function layer(data){if(!data||!data.image)return null;const image=new Image();image.src=data.image;return{image,frames:data.frames||null}}
function frame(sprite,name,fallback){if(!sprite||!sprite.image)return null;return frameRect(sprite.frames,name,fallback,sprite.image.width,sprite.image.height)}
// Starbound 的角度以数学坐标（逆时针为正）表示；Canvas 的正角却是顺时针，故在此取反。
function draw(sprite,name,x,y,angle=0,scale=4,mirror=false,fallback="idle.1"){if(!sprite||!sprite.image.complete||!sprite.image.naturalWidth)return;const f=frame(sprite,name,fallback);ctx.save();ctx.translate(x,y);ctx.scale(mirror?-scale:scale,scale);ctx.rotate(-angle);ctx.drawImage(sprite.image,f.x,f.y,f.w,f.h,-f.w/2,-f.h/2,f.w,f.h);ctx.restore()}
// .frames 的每个 humanoid 图层都以相同的 43×43 原点对齐；旋转中心来自 humanoid.config，
// 不能把贴图中心或胸部位置当作肩膀。
function drawArm(sprite,name,root,rotationCenter,angle,mirror,fallback){if(!sprite||!sprite.image.complete||!sprite.image.naturalWidth)return;const f=frame(sprite,name,fallback),cx=Number(rotationCenter[0])||0,cy=Number(rotationCenter[1])||0,pivotX=f.w/2+cx,pivotY=f.h/2-cy;ctx.save();ctx.translate(root.x+facing*cx*PoseModel.scale,root.y-cy*PoseModel.scale);ctx.scale(mirror?-PoseModel.scale:PoseModel.scale,PoseModel.scale);ctx.rotate(-angle);ctx.drawImage(sprite.image,f.x,f.y,f.w,f.h,-pivotX,-pivotY,f.w,f.h);ctx.restore()}
// 武器 stance 只支配手臂；静态预览中的躯干始终保持站立帧，不能跟随 swim/run 手臂帧。
function bodyFrame(){return "idle.1"}
function screenVector(x,y,angle,mirror){const c=Math.cos(angle),s=Math.sin(angle),rx=c*x-s*y,ry=-s*x-c*y;return{x:mirror?-rx:rx,y:ry}}
function rotateGame(point,angle){const c=Math.cos(angle),s=Math.sin(angle);return{x:c*point.x-s*point.y,y:s*point.x+c*point.y}}
// 与 weapon.lua 相同：先 translate weaponOffset，再绕 weaponRotationCenter 旋转；最后由 Humanoid 绕肩部转动。
function weaponAnchor(hand,armAngle,weaponRotation,partOffset,stanceOffset,rotationCenter){const center={x:Number(rotationCenter[0])||0,y:Number(rotationCenter[1])||0},local={x:(Number(partOffset[0])||0)+(Number(stanceOffset[0])||0)-center.x,y:(Number(partOffset[1])||0)+(Number(stanceOffset[1])||0)-center.y},rotated=rotateGame(local,weaponRotation),group={x:center.x+rotated.x,y:center.y+rotated.y},v=screenVector(group.x*PoseModel.unitPixels,group.y*PoseModel.unitPixels,armAngle,facing<0);return{x:hand.x+v.x,y:hand.y+v.y}}
function configPoint(root,point,center,angle){const cx=Number(center[0])||0,cy=Number(center[1])||0,px=Number(point[0])||0,py=Number(point[1])||0,pivot={x:root.x+facing*cx*PoseModel.scale,y:root.y-cy*PoseModel.scale},v=screenVector((px-cx)*PoseModel.scale,(py-cy)*PoseModel.scale,angle,facing<0);return{x:pivot.x+v.x,y:pivot.y+v.y}}
function drawGeneratedWeapon(hand,angle,rotation,stanceOffset){if(!generatedWeapon)return;const parts=generatedWeapon.parts.filter(p=>p&&p.image&&p.image.complete&&p.image.naturalWidth);if(!parts.length)return;const total=parts.reduce((n,p)=>n+p.image.width,0),base=generatedWeapon.baseOffset||[0,0];let cursor=0;for(const part of parts){const localX=(cursor+part.image.width/2-total/2)*PoseModel.scale+((Number(base[0])||0)+(Number(stanceOffset[0])||0))*PoseModel.unitPixels,localY=((Number(base[1])||0)+(Number(stanceOffset[1])||0))*PoseModel.unitPixels,v=screenVector(localX,localY,angle+rotation,facing<0);draw(part,"",hand.x+v.x,hand.y+v.y,angle+rotation,PoseModel.scale,facing<0,"");cursor+=part.image.width}}
// 网格以身体原点对齐：每格 = 1 世界单位 = 8 游戏像素；穿过原点的两条轴线稍亮。
function drawGrid(root){const u=PoseModel.unitPixels,line=(x1,y1,x2,y2)=>{ctx.beginPath();ctx.moveTo(x1,y1);ctx.lineTo(x2,y2);ctx.stroke()};ctx.save();ctx.lineWidth=1;ctx.strokeStyle=themeColor("--grid","rgba(120,150,200,0.09)");for(let x=root.x%u;x<scene.width;x+=u)line(Math.round(x)+.5,0,Math.round(x)+.5,scene.height);for(let y=root.y%u;y<scene.height;y+=u)line(0,Math.round(y)+.5,scene.width,Math.round(y)+.5);ctx.strokeStyle=themeColor("--grid-axis","rgba(120,150,200,0.22)");line(Math.round(root.x)+.5,0,Math.round(root.x)+.5,scene.height);line(0,Math.round(root.y)+.5,scene.width,Math.round(root.y)+.5);ctx.restore()}
function render(){syncCanvas();ctx.clearRect(0,0,scene.width,scene.height);const root={x:scene.width/2,y:scene.height*0.556};drawGrid(root);const p=PoseModel,s=stance(),ar=(Number(s.armRotation)||0)*Math.PI/180,wr=(Number(s.weaponRotation)||0)*Math.PI/180,o=s.weaponOffset||[0,0],rotationCenter=s.weaponRotationCenter||[0,0],angle=aim+ar,frontCenter=humanoidConfig.frontArmRotationCenter||[-3,-1],backCenter=humanoidConfig.backArmRotationCenter||[-2,0],handPosition=humanoidConfig.frontHandPosition||[8,-3],shoulder=configPoint(root,frontCenter,frontCenter,0),hand=configPoint(root,handPosition,frontCenter,angle),weapon=weaponAnchor(hand,angle,wr,itemPartOffset,o,rotationCenter),frontFrame=s.frontArmFrame||"rotation",backFrame=s.backArmFrame||"rotation",twoHanded=Boolean(item&&item.twoHanded);drawArm(assets.backArm,twoHanded?backFrame:"idle.1",root,backCenter,twoHanded?angle:0,facing<0,"idle.1");draw(assets.body,bodyFrame(s),root.x,root.y,0,p.scale,facing<0);draw(assets.head,"normal",root.x,root.y,0,p.scale,facing<0,"normal");draw(assets.hair,"normal",root.x,root.y,0,p.scale,facing<0,"normal");draw(assets.face,"idle.1",root.x,root.y,0,p.scale,facing<0);if(generatedWeapon)drawGeneratedWeapon(hand,angle,wr,o);else draw(assets.item,itemFrame||"off",weapon.x,weapon.y,angle+wr,p.scale,facing<0,"off");drawArm(assets.frontArm,frontFrame,root,frontCenter,angle,facing<0,"rotation");if($("showGuides").checked){ctx.strokeStyle=themeColor("--aim","#69c8ff");ctx.lineWidth=2;ctx.beginPath();ctx.moveTo(shoulder.x,shoulder.y);ctx.lineTo(shoulder.x+Math.cos(aim)*facing*140,shoulder.y-Math.sin(aim)*140);ctx.stroke();ctx.fillStyle=themeColor("--hand","#ffae4a");ctx.beginPath();ctx.arc(hand.x,hand.y,5,0,Math.PI*2);ctx.fill();ctx.fillStyle=themeColor("--origin-label","#7f8ea6");ctx.font="11px \"Segoe UI\", \"Microsoft YaHei UI\", sans-serif";ctx.textBaseline="top";ctx.fillText(t("bodyOrigin"),root.x+6,root.y+6)}}
// ---------- 保存：只把真正改过的值交给后端，后端负责原位改写或生成 Patch ----------
const clone=v=>v===undefined?undefined:JSON.parse(JSON.stringify(v)),same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
// stance 路径是 "a.b.0.c" 形式；按原始 JSON 的结构把数组下标转成数字。
function pathSegments(path){const out=[];let node=original;for(const part of path.split(".")){const key=Array.isArray(node)?Number(part):part;out.push(key);node=node==null?undefined:node[key]}return out}
function valueAt(value,segments){return segments.reduce((v,k)=>v==null?undefined:v[k],value)}
function collectEdits(){if(!item||!original)return[];const edits=collectItemEdits(original,item);for(const path of stancePaths){const base=pathSegments(path);edits.push(...stanceFieldEdits(valueAt(original,base),valueAt(item,base),base))}if(!same(itemPartOffset.map(Number),initialPart.offset.map(Number)))edits.push({path:initialPart.source==="baseOffset"?["baseOffset"]:["animationCustom","animatedParts","parts",initialPart.name,"properties","offset"],value:itemPartOffset.map(Number)});return edits}
function refreshDirty(){const dirty=collectEdits().length>0;$("dirtyBadge").hidden=!dirty;$("saveItem").disabled=!dirty;$("exportPatch").disabled=!dirty}
function setSaveInfo(key,values={},state="",text=""){saveState={key,values,state,text};renderSaveInfo()}
function renderSaveInfo(){const node=$("saveInfo");node.textContent=saveState.key?t(saveState.key,saveState.values):saveState.text;node.dataset.state=saveState.state}
function isVanillaAsset(path){const norm=p=>p.replace(/\\/g,"/").replace(/\/+$/,"").toLowerCase(),packed=norm($("root").value)+"/assets/packed/";return norm(path).startsWith(packed)}
// 保存时以发请求那一刻的快照作为新基线：请求途中继续输入的值仍算未保存；期间若已换成别的物品，旧回调直接作废。
async function saveItem(){
  History.close();
  const edits=collectEdits();if(!edits.length||saving)return;
  // 写回前先弹窗逐项列出“旧值 → 新值”，确认后才真正改文件；原版资源额外给出警告。
  // 路径、物品代次、改动和保存基线都在弹窗前一次取好：写入的必须正是弹窗里展示的那个文件和那些值。
  const generation=itemGeneration,path=loadedPath,snapshot=clone(item),partSnapshot=[...itemPartOffset];
  saving=true;
  let confirmed=false;try{confirmed=await confirmSave(edits,path,isVanillaAsset(path))}finally{if(!confirmed)saving=false}
  if(generation!==itemGeneration||path!==loadedPath){saving=false;setSaveInfo("saveItemChanged",{},"warn");return}
  if(!confirmed){setSaveInfo("saveCancelled");return}
  try{
    const result=await invoke("save_activeitem",{path,edits,backup:$("confirmBackup").checked});
    if(generation!==itemGeneration)return;
    original=snapshot;initialPart.offset=partSnapshot;refreshDirty();
    setSaveInfo(result.backup?"savedBackup":result.existingBackup?"savedBackupKept":"saved",{count:result.changed,backup:result.backup||result.existingBackup},"ok");
  }catch(e){if(generation===itemGeneration)setSaveInfo(null,{},"error",String(e))}
  finally{saving=false}
}
async function exportPatch(){
  const edits=collectEdits();if(!edits.length)return;
  const generation=itemGeneration;
  try{
    const result=await invoke("export_patch",{path:loadedPath,root:$("root").value,edits});
    if(result&&generation===itemGeneration)setSaveInfo(result.assetPath?"exported":"exportedNoPath",{count:result.ops,file:result.file,asset:result.assetPath},"ok");
  }catch(e){if(generation===itemGeneration)setSaveInfo(null,{},"error",String(e))}
}
// 加载与预览都只在“当前这一次请求”成功后才切换界面状态；较早发出、较晚返回的结果直接丢弃。
let loadSeq=0,previewSeq=0;
async function fetchPreview(root,path,species){const data=await invoke("preview_assets",{root,activeitemPath:path,species});const generated=data.generatedWeapon?{parts:(data.generatedWeapon.parts||[]).map(layer),baseOffset:data.generatedWeapon.baseOffset||[0,0]}:null,layers={};Object.entries(data).forEach(([key,value])=>{if(!["generatedWeapon","itemPartOffset","itemPartName","itemPartOffsetSource","itemFrame","itemAnimationFile","humanoidConfig"].includes(key))layers[key]=layer(value)});const all=[...Object.values(layers),...(generated?generated.parts:[])];await Promise.all(all.filter(v=>v&&v.image).map(v=>v.image.decode?v.image.decode().catch(()=>{}):Promise.resolve()));return{data,layers,generated,species}}
// fresh=true 表示刚打开物品：用文件里的值重设基础偏移和保存基线；否则（换种族、换根目录）只刷新贴图，保留正在编辑的值。
function applyPreview({data,layers,generated},fresh){humanoidConfig=data.humanoidConfig||{};itemFrame=typeof data.itemFrame==="string"?data.itemFrame:"";itemAnimationFile=typeof data.itemAnimationFile==="string"?data.itemAnimationFile:"";if(fresh){itemPartOffset=Array.isArray(data.itemPartOffset)?data.itemPartOffset:[0,0];itemPartName=data.itemPartName||"middle";itemPartOffsetSource=data.itemPartOffsetSource||"animationCustom";initialPart={offset:[...itemPartOffset],source:itemPartOffsetSource,name:itemPartName};$("baseOffsetX").value=itemPartOffset[0]||0;$("baseOffsetY").value=itemPartOffset[1]||0;setBaseInfo()}else if(generated)generated.baseOffset=[...itemPartOffset];generatedWeapon=generated;assets=layers;fillArmFrames();render()}
// 预览请求同时记下发起时的物品代次：物品已切换（哪怕序号仍是最新）就丢弃，避免把旧物品的贴图画到新物品上。
async function preview(){if(!item||!loadedPath)return;const token=++previewSeq,generation=itemGeneration,path=loadedPath,root=$("root").value,species=$("species").value,current=()=>token===previewSeq&&generation===itemGeneration&&path===loadedPath&&root===$("root").value&&species===$("species").value;try{const result=await fetchPreview(root,path,species);if(current())applyPreview(result,false)}catch(e){if(current())status(String(e),true)}}
function preferredStance(paths){return paths.find(path=>path==="primaryAbility.stances.idle")||paths.find(path=>path.split(".").pop()==="idle")||paths[0]}
// 唯一的加载入口：浏览、拖放、最近记录、手动输入都走这里。路径、姿势列表、预览和最近记录在同一次成功后一起更新。
async function load(path=$("itemPath").value){path=String(path||"").trim();if(!path)return;const token=++loadSeq;let species=$("species").value,root=$("root").value;previewSeq++;try{const nextItem=await invoke("load_activeitem",{path}),paths=await invoke("find_stances",{value:nextItem});let result=await fetchPreview(root,path,species);if(token!==loadSeq)return;
  // 加载途中换了根目录或种族：先按当前设置重新取资源，再按首次加载提交，基础偏移和保存基线都以最新结果为准。
  while(root!==$("root").value||species!==$("species").value){root=$("root").value;species=$("species").value;result=await fetchPreview(root,path,species);if(token!==loadSeq)return}
  itemGeneration++;previewSeq++;if($("saveConfirm").open)$("saveConfirm").close("");item=nextItem;original=clone(nextItem);stancePaths=paths;setSaveInfo("saveHint");loadedPath=lastLoadedPath=path;$("itemPath").value=path;const select=$("stance");select.innerHTML="";paths.forEach(p=>select.add(new Option(p,p)));currentPath=preferredStance(paths);select.value=currentPath||"";applyPreview(result,true);populate();refreshDirty();History.reset();statusKey("loaded",{count:paths.length,kind:t(generatedWeapon?"randomTemplate":"fixedTemplate")});rememberItem(path)}catch(e){if(token===loadSeq)status(String(e),true)}}
const ROOT_KEY="itemPoseEditor.starboundRoot",saveRoot=()=>{try{localStorage.setItem(ROOT_KEY,$("root").value.trim())}catch(_){ }};$("browseRoot").onclick=async()=>{const path=await invoke("choose_starbound_root");if(path){$("root").value=path;saveRoot();statusKey("rootSelected")}};$("root").addEventListener("change",saveRoot);$("browseItem").onclick=async()=>{const path=await invoke("choose_activeitem");if(path)await load(path)};$("stance").onchange=e=>{History.close();currentPath=e.target.value;populate()};$("saveItem").onclick=saveItem;$("exportPatch").onclick=exportPatch;$("flip").onclick=()=>{facing*=-1;render()};$("species").onchange=preview;$("showGuides").onchange=render;$("language").onchange=e=>{uiLanguage=e.target.value;try{localStorage.setItem("itemPoseEditor.language",uiLanguage)}catch(_){ }applyLanguage()};fields.forEach(id=>$(id).addEventListener("input",update));ITEM_TEXT_FIELDS.forEach(id=>$(id).addEventListener("input",updateItemText));$("rarity").addEventListener("change",updateRarity);baseFields.forEach(id=>$(id).addEventListener("input",updateBase));canvas.addEventListener("pointermove",e=>{if(e.buttons!==1)return;const r=canvas.getBoundingClientRect(),rootX=r.width/2,rootY=r.height*.556,x=e.clientX-r.left-rootX,y=rootY-(e.clientY-r.top);aim=Math.atan2(y,x*facing);render()});if(window.ResizeObserver)new ResizeObserver(()=>render()).observe(canvas);else window.addEventListener("resize",render);
// 最近打开的 ActiveItem：存在 localStorage，作为路径输入框的下拉建议。
const RECENT_KEY="itemPoseEditor.recentItems",RECENT_MAX=8;
function recentItems(){try{const list=JSON.parse(localStorage.getItem(RECENT_KEY)||"[]");return Array.isArray(list)?list.filter(v=>typeof v==="string"):[]}catch(_){return[]}}
function renderRecent(){const list=$("recentItems");list.innerHTML="";recentItems().forEach(path=>list.append(new Option(path)))}
function rememberItem(path){path=String(path||"").trim();if(!path)return;const list=[path,...recentItems().filter(v=>v.toLowerCase()!==path.toLowerCase())].slice(0,RECENT_MAX);try{localStorage.setItem(RECENT_KEY,JSON.stringify(list))}catch(_){ }renderRecent()}
// 手动输入或从下拉里选中路径后，按回车 / 失焦即加载。
let lastLoadedPath="";$("itemPath").addEventListener("change",()=>{const path=$("itemPath").value.trim();if(path&&path!==lastLoadedPath){lastLoadedPath=path;load(path)}});$("itemPath").addEventListener("input",e=>{const path=$("itemPath").value.trim();if(e.inputType===undefined||e.inputType==="insertReplacementText")if(path&&path!==lastLoadedPath&&recentItems().includes(path)){lastLoadedPath=path;load(path)}});$("itemPath").addEventListener("keydown",e=>{if(e.key==="Enter"){lastLoadedPath=$("itemPath").value.trim();if(lastLoadedPath)load(lastLoadedPath)}});

// 拖拽导入：.activeitem 文件 → 加载物品；含 assets/packed 的文件夹 → 设为 Starbound 根目录。
// Tauri 会拦截系统的文件拖放事件并给出真实路径（网页自身的 drop 事件拿不到路径）。
// 遮罩的提示和松手后的处理共用 classifyDrop，判断结果始终一致。
const isActiveItem=path=>/\.activeitem$/i.test(path);
async function inspectPath(path){try{return await invoke("inspect_drop_path",{path})}catch(_){return{kind:"missing"}}}
async function classifyDrop(paths){paths=(paths||[]).map(String);const file=paths.find(isActiveItem);if(file)return{file};let folder=false;for(const path of paths){const info=await inspectPath(path);if(info.kind==="root")return{root:info.root};if(info.kind==="folder")folder=true}return{folder}}
let dragSeq=0;
function setDropState(state){const overlay=$("dropOverlay"),title=$("dropTitle");overlay.classList.add("active");overlay.classList.toggle("checking",state==="checking");overlay.classList.toggle("invalid",state==="invalid");title.dataset.i18n=state==="invalid"?"dropInvalid":"dropTitle";title.textContent=t(title.dataset.i18n)}
async function showDrop(paths){const token=++dragSeq;if(!paths){setDropState("checking");return}setDropState(paths.some(isActiveItem)?"ok":"checking");const result=await classifyDrop(paths);if(token===dragSeq&&$("dropOverlay").classList.contains("active"))setDropState(result.file||result.root?"ok":"invalid")}
function hideDrop(){dragSeq++;$("dropOverlay").classList.remove("active","invalid","checking")}
async function handleDrop(paths){hideDrop();const result=await classifyDrop(paths);if(result.file){await load(result.file);return}if(result.root){$("root").value=result.root;saveRoot();statusKey("rootSelected");await preview();return}statusKey(result.folder?"dropNotRoot":"dropRejected",{},true)}
function onDragDrop(type,payload){if(type==="enter")showDrop(payload&&payload.paths);else if(type==="over"){if(!$("dropOverlay").classList.contains("active"))showDrop(null)}else if(type==="drop")handleDrop(payload&&payload.paths);else hideDrop()}
(async()=>{const T=window.__TAURI__;if(!T)return;try{const view=T.webview&&T.webview.getCurrentWebview&&T.webview.getCurrentWebview();if(view&&view.onDragDropEvent){await view.onDragDropEvent(e=>onDragDrop(e.payload.type,e.payload));return}}catch(_){ }if(T.event&&T.event.listen)for(const type of["enter","over","drop","leave"])T.event.listen("tauri://drag-"+type,e=>onDragDrop(type,e.payload)).catch(()=>{})})();
// 浏览器调试时阻止把文件拖进来直接打开页面。
["dragover","drop"].forEach(name=>window.addEventListener(name,e=>e.preventDefault()));

(async()=>{applyLanguage();renderRecent();try{let saved="";try{saved=localStorage.getItem(ROOT_KEY)||""}catch(_){ }$("root").value=saved||await invoke("default_root");statusKey("selectItem")}catch(e){status(String(e),true)}})();

// ---------- 撤销 / 重做 ----------
// 每条记录是一份完整的可编辑状态快照（物品 JSON + 基础偏移）。连续输入同一处时合并成一步：
// 停顿 0.7 秒、字段失焦/提交（change）、切换姿势、撤销或保存都会结束当前这一步。
const History=(()=>{
  const LIMIT=200,IDLE_MS=700;
  const undo=[],redo=[];let committed=null,open=false,timer=0;
  const snap=()=>item?{item:clone(item),part:[...itemPartOffset],source:itemPartOffsetSource,path:currentPath}:null;
  const sameState=(a,b)=>a&&b&&same(a.item,b.item)&&same(a.part,b.part);
  function refresh(){$("undoEdit").disabled=!undo.length;$("redoEdit").disabled=!redo.length}
  function close(){clearTimeout(timer);if(!open)return;open=false;const now=snap();if(sameState(undo[undo.length-1],now))undo.pop();else{committed=now;redo.length=0}refresh()}
  function touch(){if(!item)return;if(!open){if(!committed)committed=snap();undo.push({...committed,path:currentPath});if(undo.length>LIMIT)undo.shift();open=true}clearTimeout(timer);timer=setTimeout(close,IDLE_MS);refresh()}
  function restore(entry){item=clone(entry.item);itemPartOffset=[...entry.part];itemPartOffsetSource=entry.source;if(generatedWeapon)generatedWeapon.baseOffset=[...itemPartOffset];if(entry.path&&stancePaths.includes(entry.path)){currentPath=entry.path;$("stance").value=entry.path}setBaseInfo();populate();refreshDirty();committed=snap()}
  // 撤销时跳回被改动的那个姿势，免得“撤了但看不到变化”。
  function step(from,to,kind){close();if(!from.length||saving)return;const entry=from.pop();to.push({...snap(),path:entry.path});restore(entry);refresh();statusKey(kind,{stance:entry.path||""})}
  return{
    touch,close,
    undo:()=>step(undo,redo,"undone"),
    redo:()=>step(redo,undo,"redone"),
    reset(){clearTimeout(timer);open=false;undo.length=0;redo.length=0;committed=snap();refresh()}
  };
})();
fields.concat(baseFields,ITEM_TEXT_FIELDS).forEach(id=>$(id).addEventListener("change",()=>History.close()));
$("undoEdit").onclick=History.undo;$("redoEdit").onclick=History.redo;
// Ctrl+Z 撤销；Ctrl+Y 或 Ctrl+Shift+Z 重做。路径输入框和名称/描述文本框保留浏览器自带的文字撤销（工具栏按钮仍是整体撤销）。
window.addEventListener("keydown",e=>{
  if(!(e.ctrlKey||e.metaKey)||e.altKey)return;
  const key=e.key.toLowerCase();if(key!=="z"&&key!=="y")return;
  if($("saveConfirm").open)return;
  const target=e.target;if(target&&(target.id==="root"||target.id==="itemPath"||ITEM_TEXT_FIELDS.includes(target.id)))return;
  e.preventDefault();
  if(key==="y"||e.shiftKey)History.redo();else History.undo();
},true);

// ---------- 写回确认 ----------
const fmtValue=v=>v===undefined||v===null?t("noValue"):v===""?"\"\"":Array.isArray(v)?"["+v.map(x=>typeof x==="number"?+x.toFixed(4):x).join(", ")+"]":typeof v==="number"?String(+v.toFixed(4)):String(v);
const isStanceField=field=>Object.prototype.hasOwnProperty.call(STANCE_DEFAULTS,field);
function describeEdit(edit){
  const field=edit.path[edit.path.length-1];
  if(isItemInfoEdit(edit))return{where:t("itemInfoWide"),field,before:valueAt(original,edit.path),after:edit.value};
  if(!isStanceField(field))return{where:t("itemWide"),field:"baseOffset",before:initialPart.offset,after:edit.value};
  const before=valueAt(original,edit.path);
  return{where:edit.path.slice(0,-1).join("."),field,before:before===undefined?STANCE_DEFAULTS[field]:before,after:edit.value};
}
function confirmSave(edits,path,vanilla){
  const dialog=$("saveConfirm"),list=$("confirmList");
  $("confirmFile").textContent=path;
  $("confirmVanilla").hidden=!vanilla;
  $("confirmCount").textContent=t("confirmCount",{count:edits.length});
  list.innerHTML="";
  let lastWhere=null;
  for(const edit of edits){
    const d=describeEdit(edit);
    if(d.where!==lastWhere){const head=document.createElement("li");head.className="where mono";head.textContent=d.where;list.append(head);lastWhere=d.where}
    const row=document.createElement("li");row.className=typeof d.before==="string"||typeof d.after==="string"?"change text":"change";
    const name=document.createElement("span");name.className="field-name mono";name.textContent=d.field;
    const from=document.createElement("span");from.className="old mono";from.textContent=fmtValue(d.before);
    const arrow=document.createElement("span");arrow.className="arrow";arrow.textContent="→";
    const to=document.createElement("span");to.className="new mono";to.textContent=fmtValue(d.after);
    row.append(name,from,arrow,to);list.append(row);
  }
  dialog.returnValue="";
  return new Promise(resolve=>{
    dialog.addEventListener("close",()=>resolve(dialog.returnValue==="ok"),{once:true});
    dialog.showModal();$("confirmCancel").focus();
  });
}
// .bak 备份默认不生成；勾选状态记在本地，下次打开仍然保持。
const BACKUP_KEY="itemPoseEditor.makeBackup";
try{$("confirmBackup").checked=localStorage.getItem(BACKUP_KEY)==="1"}catch(_){ }
$("confirmBackup").addEventListener("change",e=>{try{localStorage.setItem(BACKUP_KEY,e.target.checked?"1":"0")}catch(_){ }});
