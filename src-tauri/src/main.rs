#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use serde_json::{json, Map, Value};
use std::{fs, path::{Path, PathBuf}};

mod save;

fn err(message: impl Into<String>) -> String { message.into() }
// Starbound 的 JSON 文件允许 // 与 /* ... */ 注释，也接受字符串内的原始换行；serde_json 不允许。
// 字符串中的网址、转义引号和 "//" 保持原样，原始换行会规范化成 JSON 的 \n 转义。
fn strip_json_comments(raw: &str) -> String {
  let chars: Vec<char>=raw.chars().collect(); let mut output=String::with_capacity(raw.len()); let mut index=0; let mut in_string=false; let mut escaped=false;
  while index<chars.len() {
    let current=chars[index];
    if in_string {
      if current=='\r' || current=='\n' { output.push('\\'); output.push('n'); if current=='\r' && chars.get(index+1)==Some(&'\n') { index+=1; } index+=1; continue; }
      output.push(current);
      if escaped { escaped=false; } else if current=='\\' { escaped=true; } else if current=='"' { in_string=false; }
      index+=1; continue;
    }
    if current=='"' { in_string=true; output.push(current); index+=1; continue; }
    if current=='/' && chars.get(index+1)==Some(&'/') { index+=2; while index<chars.len() && chars[index]!='\n' && chars[index]!='\r' { index+=1; } continue; }
    if current=='/' && chars.get(index+1)==Some(&'*') { index+=2; while index+1<chars.len() && !(chars[index]=='*' && chars[index+1]=='/') { if chars[index]=='\n' || chars[index]=='\r' { output.push(chars[index]); } index+=1; } if index+1<chars.len() { index+=2; } continue; }
    output.push(current); index+=1;
  }
  output
}
fn parse_jsonc(raw: &str) -> Result<Value, serde_json::Error> { serde_json::from_str(&strip_json_comments(raw)) }
fn root_dir() -> PathBuf { std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")) }
fn game_root() -> PathBuf {
  if let Some(root) = std::env::var_os("STARBOUND_ROOT").map(PathBuf::from) { return root; }
  let executable=std::env::current_exe().ok().and_then(|path|path.parent().map(Path::to_path_buf));
  let current=root_dir();
  for start in executable.iter().chain(std::iter::once(&current)) {
    for candidate in start.ancestors() { if candidate.join("assets/packed").is_dir() { return candidate.to_path_buf(); } }
  }
  // 通过安装包装到别处时，exe 不在游戏目录里：再到常见的 Steam 库里找一找。
  if let Some(found)=steam_starbound_dirs().into_iter().find(|path|path.join("assets/packed").is_dir()) { return found; }
  executable.unwrap_or_else(root_dir)
}
fn steam_starbound_dirs() -> Vec<PathBuf> {
  let mut steam_roots: Vec<PathBuf>=["ProgramFiles(x86)","ProgramFiles"].iter().filter_map(|key|std::env::var_os(key)).map(|dir|PathBuf::from(dir).join("Steam")).collect();
  steam_roots.push(PathBuf::from(r"C:\Program Files (x86)\Steam"));
  let mut libraries: Vec<PathBuf>=Vec::new();
  for steam in &steam_roots {
    libraries.push(steam.clone());
    // libraryfolders.vdf 里每个库一行："path"		"D:\\SteamLibrary"
    if let Ok(vdf)=fs::read_to_string(steam.join("steamapps/libraryfolders.vdf")) {
      for line in vdf.lines() {
        let parts: Vec<&str>=line.split('"').collect();
        if parts.len()>=4 && parts[1].eq_ignore_ascii_case("path") { libraries.push(PathBuf::from(parts[3].replace("\\\\","\\"))); }
      }
    }
  }
  libraries.into_iter().map(|library|library.join("steamapps/common/Starbound")).collect()
}

#[tauri::command]
fn default_root() -> String { game_root().to_string_lossy().to_string() }

#[tauri::command]
fn choose_starbound_root() -> Option<String> { rfd::FileDialog::new().set_title("选择 Starbound 根目录").pick_folder().map(|path|path.to_string_lossy().to_string()) }

#[tauri::command]
fn choose_activeitem() -> Option<String> { rfd::FileDialog::new().set_title("选择 ActiveItem 文件").add_filter("Starbound ActiveItem", &["activeitem"]).pick_file().map(|path|path.to_string_lossy().to_string()) }

// 检查拖入窗口的路径：文件夹本身或其上级含 assets/packed 时才算 Starbound 根目录。
#[tauri::command]
fn inspect_drop_path(path: String) -> Value {
  let path=Path::new(&path);
  if path.is_file() { return json!({"kind":"file"}); }
  if !path.is_dir() { return json!({"kind":"missing"}); }
  match path.ancestors().find(|candidate|candidate.join("assets/packed").is_dir()) {
    Some(root) => json!({"kind":"root","root":root.to_string_lossy()}),
    None => json!({"kind":"folder"}),
  }
}

#[tauri::command]
fn load_activeitem(path: String) -> Result<Value, String> {
  let raw = fs::read_to_string(&path).map_err(|e| err(format!("无法读取 ActiveItem：{e}")))?;
  parse_jsonc(&raw).map_err(|e| err(format!("ActiveItem JSON 无效：{e}")))
}

fn scan_stances(value: &Value, prefix: &str, found: &mut Vec<String>) {
  match value {
    Value::Object(map) => {
      if map.contains_key("weaponOffset") || map.contains_key("armRotation") || map.contains_key("weaponRotation") { found.push(prefix.trim_end_matches('.').to_string()); }
      for (key, child) in map { scan_stances(child, &format!("{prefix}{key}."), found); }
    }
    Value::Array(items) => for (index, child) in items.iter().enumerate() { scan_stances(child, &format!("{prefix}{index}."), found); },
    _ => {}
  }
}

#[tauri::command]
fn find_stances(value: Value) -> Vec<String> { let mut found=Vec::new(); scan_stances(&value,"",&mut found); found.sort(); found.dedup(); found }

fn data_url(path: &Path) -> Option<String> { let bytes=fs::read(path).ok()?; Some(format!("data:image/png;base64,{}", base64_encode(&bytes))) }
fn base64_encode(data: &[u8]) -> String { const T:&[u8;64]=b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/"; let mut out=String::new(); for c in data.chunks(3) { let n=((c[0]as u32)<<16)|((c.get(1).copied().unwrap_or(0)as u32)<<8)|c.get(2).copied().unwrap_or(0)as u32; out.push(T[(n>>18)as usize]as char);out.push(T[((n>>12)&63)as usize]as char);out.push(if c.len()>1{T[((n>>6)&63)as usize]as char}else{'='});out.push(if c.len()>2{T[(n&63)as usize]as char}else{'='}); }out }
fn first_existing(paths: Vec<PathBuf>) -> Option<PathBuf> { paths.into_iter().find(|p|p.is_file()) }
fn read_frames(path: &Path) -> Option<Value> { fs::read_to_string(path).ok().and_then(|raw| parse_jsonc(&raw).ok()) }
fn sprite_layer(image: &Path, frames: Option<&Path>) -> Option<Value> { data_url(image).map(|image| json!({"image": image, "frames": frames.and_then(read_frames)})) }
// Mod weapons often use <image-name>.frames instead of default.frames. The image-specific table
// has priority because it describes the exact spritesheet selected by animationParts.
fn frames_for_image(image: &Path, default_frames: &Path) -> Option<PathBuf> {
  let sibling=image.with_extension("frames");
  if sibling.is_file() { Some(sibling) } else if default_frames.is_file() { Some(default_frames.to_path_buf()) } else { None }
}
fn image_path(root: &Path, active: &Path, name: &str) -> PathBuf {
  let clean=name.split('?').next().unwrap_or(name);
  if !clean.starts_with('/') { return active.parent().unwrap_or(Path::new(".")).join(clean); }
  // Mod 的虚拟绝对路径首先在该 Mod 根目录中解析，随后才回退到 packed 资源。
  let mut ancestor=active.parent();
  while let Some(directory)=ancestor {
    if directory.join("items").is_dir() {
      let candidate=directory.join(clean.trim_start_matches('/'));
      if candidate.is_file() { return candidate; }
    }
    ancestor=directory.parent();
  }
  root.join("assets/packed").join(clean.trim_start_matches('/'))
}
fn base_offset(value: &Value) -> Value {
  value.get("baseOffset").cloned().unwrap_or_else(||json!([0.0, 0.0]))
}
/// 固定武器的贴图、帧和偏移的解析结果。
struct FixedItem { image: PathBuf, frames: Option<PathBuf>, frame: Option<String>, part: String, offset: Value, source: &'static str, animation_file: Option<String> }

/// animationCustom 按 Starbound 的 jsonMerge 规则合并到 .animation 上：对象递归合并，其余值直接覆盖。
fn merge_json(base: &mut Value, over: &Value) {
  match (base, over) {
    (Value::Object(base), Value::Object(over)) => { for (key,value) in over { merge_json(base.entry(key.clone()).or_insert(Value::Null),value); } }
    (base, over) => { *base=over.clone(); }
  }
}

/// 把 `path.png:frame?directives` 拆成图片路径和帧名。帧名里还带没法解析的标签（如 `<frame>`）时丢弃，交给前端回退。
fn split_image_ref(reference: &str) -> (String, Option<String>) {
  let clean=reference.split('?').next().unwrap_or(reference);
  let file_start=clean.rfind('/').map(|i|i+1).unwrap_or(0);
  match clean[file_start..].find(':') {
    Some(colon) => {
      let (path,frame)=(&clean[..file_start+colon],&clean[file_start+colon+1..]);
      (path.to_string(),Some(frame.to_string()).filter(|f|!f.is_empty() && !f.contains('<')))
    }
    None => (clean.to_string(),None),
  }
}

/// 部件的静态图片：默认状态（stateTypes.*.default）里的 properties.image 会覆盖部件本身的 properties.image，
/// 和游戏里状态属性叠在部件属性上的规则一致；默认状态都没写图片时才用部件本身的。
fn part_image_template(animation: &Value, part: &str) -> Option<String> {
  let definition=animation.pointer(&format!("/animatedParts/parts/{part}"))?;
  let nonempty=|value: Option<&Value>| value.and_then(Value::as_str).filter(|s|!s.is_empty()).map(str::to_string);
  if let Some(part_states)=definition.get("partStates").and_then(Value::as_object) {
    for (state_type,states) in part_states {
      let Some(states)=states.as_object() else { continue };
      let default=animation.pointer(&format!("/animatedParts/stateTypes/{state_type}/default")).and_then(Value::as_str);
      let chosen=default.and_then(|name|states.get(name)).or_else(||states.values().next());
      if let Some(image)=nonempty(chosen.and_then(|s|s.pointer("/properties/image"))) { return Some(image); }
    }
  }
  nonempty(definition.pointer("/properties/image"))
}

fn resolve_fixed_item(root: &Path, active: &Path, active_json: &Value) -> Option<FixedItem> {
  let item_dir=active.parent().unwrap_or(Path::new("."));
  let configured=active_json.get("animationParts").and_then(Value::as_object);
  let direct=|part: &str| configured.and_then(|p|p.get(part)).and_then(Value::as_str).filter(|v|!v.is_empty()).map(str::to_string);
  let animation_path=active_json.get("animation").and_then(Value::as_str).map(|name|image_path(root,active,name));
  let mut animation=animation_path.as_deref().and_then(read_frames).unwrap_or(Value::Null);
  let custom=active_json.get("animationCustom").cloned().unwrap_or(Value::Null);
  if !custom.is_null() { if animation.is_null() { animation=json!({}); } merge_json(&mut animation,&custom); }
  let animation_parts: Vec<String>=animation.pointer("/animatedParts/parts").and_then(Value::as_object).map(|p|p.keys().cloned().collect()).unwrap_or_default();

  // 部件顺序：先 animationParts 里有图的常见部件名，再 animationParts 其余部件；
  // 随机模板（builderConfig）的贴图交给下面的拼接逻辑，这里不从 .animation 里猜。
  let fixed_names=["gun","weapon","bow","boomerang","blade","middle","body","handle"];
  let mut order: Vec<String>=fixed_names.iter().filter(|n|direct(n).is_some()).map(|n|n.to_string()).collect();
  if let Some(parts)=configured { for (key,value) in parts { if value.as_str().map(|s|!s.is_empty()).unwrap_or(false) && !order.contains(key) { order.push(key.clone()); } } }
  if active_json.get("builderConfig").is_none() {
    for name in fixed_names.iter().map(|n|n.to_string()).chain(animation_parts.iter().cloned()) {
      if animation_parts.contains(&name) && !order.contains(&name) { order.push(name); }
    }
  }

  let found=order.iter().find_map(|part| {
    let partimage=direct(part);
    // .animation 里的模板：替换 <partImage> 后按物品目录解析（animationParts 的相对路径属于物品），否则按 .animation 所在目录解析。
    if let Some(template)=part_image_template(&animation,part) {
      let uses_tag=template.contains("<partImage>");
      if !uses_tag || partimage.is_some() {
        let reference=template.replace("<partImage>",partimage.as_deref().unwrap_or(""));
        let (path,frame)=split_image_ref(&reference);
        let anchor=if uses_tag { active } else { animation_path.as_deref().unwrap_or(active) };
        if !path.contains('<') { let image=image_path(root,anchor,&path); if image.is_file() { return Some((part.clone(),image,frame)); } }
      }
    }
    let (path,frame)=split_image_ref(&partimage?);
    let image=image_path(root,active,&path);
    image.is_file().then(||(part.clone(),image,frame))
  });
  let (part,image,frame)=found.or_else(|| first_existing(vec![item_dir.join("body.png"),item_dir.join("gun.png")]).map(|p|("gun".to_string(),p,None)))?;

  let image_dir=image.parent().unwrap_or(item_dir);
  let frames=frames_for_image(&image,&image_dir.join("default.frames")).or_else(||frames_for_image(&image,&item_dir.join("default.frames")));
  let offset_pointer=format!("/animatedParts/parts/{part}/properties/offset");
  let is_unrand=active_json.get("builder").and_then(Value::as_str).map(|b|b.ends_with("buildunrandweapon.lua")).unwrap_or(false);
  let (offset,source)=if part=="middle" && is_unrand { (base_offset(active_json),"baseOffset") }
    else if let Some(value)=custom.pointer(&offset_pointer) { (value.clone(),"animationCustom") }
    else if let Some(value)=animation.pointer(&offset_pointer) { (value.clone(),"animation") }
    else { (json!([0.0,0.0]),"none") };
  let animation_file=animation_path.filter(|p|p.is_file()).and_then(|p|p.file_name().map(|n|n.to_string_lossy().to_string()));
  Some(FixedItem { image, frames, frame, part, offset, source, animation_file })
}
#[tauri::command]
fn preview_assets(root: String, activeitem_path: String, species: String) -> Map<String, Value> {
  let active=PathBuf::from(&activeitem_path); let root=PathBuf::from(root); let humanoid=root.join("assets/packed/humanoid").join(&species); let generic=root.join("assets/packed/humanoid");
  let mut result=Map::new(); result.insert("humanoidConfig".into(),read_frames(&root.join("assets/packed/humanoid.config")).unwrap_or_else(||json!({}))); for (key,image_name,frames_name) in [("body","malebody.png","malebody.frames"),("frontArm","frontarm.png","frontarm.frames"),("backArm","backarm.png","backarm.frames"),("head","malehead.png","malehead.frames")] { if let Some(layer)=sprite_layer(&humanoid.join(image_name),Some(&generic.join(frames_name))){result.insert(key.into(),layer);} }
  if let Some(layer)=sprite_layer(&humanoid.join("hair/male1.png"),Some(&humanoid.join("hair/default.frames"))){result.insert("hair".into(),layer);}
  if let Some(layer)=sprite_layer(&humanoid.join("emote.png"),Some(&generic.join("emote.frames"))){result.insert("face".into(),layer);}
  let active_json=fs::read_to_string(&active).ok().and_then(|raw|parse_jsonc(&raw).ok()).unwrap_or(Value::Null);
  // 固定武器：先看 animationParts / animation 文件里各部件的图片，再回退到同目录的 body.png / gun.png。
  if let Some(fixed)=resolve_fixed_item(&root,&active,&active_json) {
    if let Some(layer)=sprite_layer(&fixed.image,fixed.frames.as_deref()){result.insert("item".into(),layer);}
    if let Some(frame)=fixed.frame { result.insert("itemFrame".into(),Value::String(frame)); }
    result.insert("itemPartOffset".into(),fixed.offset);
    result.insert("itemPartName".into(),Value::String(fixed.part));
    result.insert("itemPartOffsetSource".into(),Value::String(fixed.source.into()));
    if let Some(file)=fixed.animation_file { result.insert("itemAnimationFile".into(),Value::String(file)); }
  }

  // 随机武器：复刻 buildweapon.lua 的 gunParts 顺序，将 butt / middle / barrel 等变体拼接成一支枪。
  // 变体编号由前端显式传入，便于和游戏中的随机结果逐一对照。
  if result.get("item").is_none() {
    if let Some(config)=active_json.get("builderConfig").and_then(Value::as_array).and_then(|v|v.first()) {
      if let (Some(parts),Some(order))=(config.get("animationParts").and_then(Value::as_object),config.get("gunParts").and_then(Value::as_array)) {
        let mut layers=Vec::new();
        for key in order.iter().filter_map(Value::as_str) {
          let Some(definition)=parts.get(key) else { continue };
          let Some(path_template)=definition.get("path").and_then(Value::as_str) else { continue };
          let chosen=1_u32;
          let path=image_path(&root,&active,&path_template.replace("<variant>",&chosen.to_string()));
          if let Some(layer)=sprite_layer(&path,None) { layers.push(layer); }
        }
        if !layers.is_empty() { let offset=base_offset(&active_json); result.insert("generatedWeapon".into(),json!({"parts":layers,"baseOffset":offset})); result.insert("itemPartOffset".into(),base_offset(&active_json)); result.insert("itemPartName".into(),Value::String("middle".into())); result.insert("itemPartOffsetSource".into(),Value::String("baseOffset".into())); }
      }
    }
  }
  result
}

fn main() { tauri::Builder::default().invoke_handler(tauri::generate_handler![default_root,choose_starbound_root,choose_activeitem,inspect_drop_path,load_activeitem,find_stances,preview_assets,save::save_activeitem,save::export_patch]).run(tauri::generate_context!()).expect("error while running application"); }

#[cfg(test)]
mod tests {
  use super::parse_jsonc;
  use std::{fs, path::Path};

  #[test]
  fn accepts_starbound_json_comments_without_changing_strings() {
    let value=parse_jsonc(r#"{
      // disabled weapon mode
      "url": "https://example.invalid//keep",
      "value": 1, /* temporary note */
      "quote": "a \"//\" string"
    }"#).expect("JSONC should parse");
    assert_eq!(value["url"], "https://example.invalid//keep");
    assert_eq!(value["quote"], "a \"//\" string");
  }

  #[test]
  fn normalizes_raw_newlines_inside_starbound_strings() {
    let value=parse_jsonc("{\"description\": \"first line\r\nsecond line\"}").expect("raw string newline should parse");
    assert_eq!(value["description"], "first line\nsecond line");
  }

  #[test]
  fn accepts_the_reported_mod_activeitems() {
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for path in [
      "mods/at_ext/items/active/weapons/at_ext_rf5/at_ext_rf5_2.activeitem",
      "OpenStarbound/mods/at_ext/items/active/weapons/at_ext_sg1/at_ext_sg1.activeitem",
      "OpenStarbound/mods/at_ext/items/active/weapons/at_ext_rl2/at_ext_rl2.activeitem",
      "OpenStarbound/mods/at_ext/items/active/weapons/at_ext_snp/at_ext_snp.activeitem",
    ] {
      let raw=fs::read_to_string(root.join(path)).expect("reported Mod file should exist");
      parse_jsonc(&raw).unwrap_or_else(|error| panic!("{path} should parse: {error}"));
    }
  }

  #[test]
  fn selects_rf6s_image_specific_frame_table() {
    let root=Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let image=root.join("OpenStarbound/mods/at_ext/items/active/weapons/at_ext_rf6/at_ext_rf6.png");
    let frames=super::frames_for_image(&image,&image.with_file_name("default.frames"));
    assert_eq!(frames,Some(image.with_extension("frames")));
  }

  fn fixture(name: &str, files: &[(&str, &str)]) -> std::path::PathBuf {
    let dir=std::env::temp_dir().join(format!("sbpose-{name}-{}",std::process::id()));
    let _=fs::remove_dir_all(&dir);
    for (path,content) in files { let file=dir.join(path); fs::create_dir_all(file.parent().unwrap()).unwrap(); fs::write(file,content).unwrap(); }
    dir
  }

  #[test]
  fn splits_frame_suffix_from_image_references() {
    use super::split_image_ref;
    assert_eq!(split_image_ref("rifle.png:default.4?replace=abc"),("rifle.png".into(),Some("default.4".into())));
    assert_eq!(split_image_ref("/items/a/rifle.png"),("/items/a/rifle.png".into(),None));
    assert_eq!(split_image_ref("rifle.png:<frame>"),("rifle.png".into(),None));
  }

  #[test]
  fn loads_an_image_defined_only_in_the_sibling_animation() {
    let dir=fixture("anim-only",&[
      ("items/w/rifle.activeitem",r#"{"animation":"rifle.animation"}"#),
      ("items/w/rifle.animation",r#"{"animatedParts":{"stateTypes":{},"parts":{"gun":{"properties":{"image":"rifle.png","offset":[0.5,0.25]}}}}}"#),
      ("items/w/rifle.png","png"),
    ]);
    let item=dir.join("items/w/rifle.activeitem");
    let json=parse_jsonc(&fs::read_to_string(&item).unwrap()).unwrap();
    let fixed=super::resolve_fixed_item(&dir,&item,&json).expect("image from animation");
    assert_eq!(fixed.image,dir.join("items/w/rifle.png"));
    assert_eq!(fixed.part,"gun");
    assert_eq!(fixed.offset,serde_json::json!([0.5,0.25]));
    assert_eq!(fixed.source,"animation");
    assert_eq!(fixed.animation_file.as_deref(),Some("rifle.animation"));
  }

  #[test]
  fn applies_animation_custom_frame_selector_and_offset() {
    let dir=fixture("custom-frame",&[
      ("items/shared/gun.animation",r#"{"animatedParts":{"stateTypes":{"firing":{"default":"off"}},"parts":{"gun":{"properties":{"offset":[1,1]},"partStates":{"firing":{"off":{"properties":{"image":"<partImage>"}}}}}}}}"#),
      ("items/w/br1.activeitem",r#"{"animation":"/items/shared/gun.animation","animationParts":{"gun":"br1.png"},
        "animationCustom":{"animatedParts":{"parts":{"gun":{"properties":{"offset":[0.125,0]},"partStates":{"firing":{"off":{"properties":{"image":"<partImage>:default.4"}}}}}}}}}"#),
      ("items/w/br1.png","png"),
      ("items/w/br1.frames","{}"),
    ]);
    let item=dir.join("items/w/br1.activeitem");
    let json=parse_jsonc(&fs::read_to_string(&item).unwrap()).unwrap();
    let fixed=super::resolve_fixed_item(&dir,&item,&json).expect("fixed item");
    assert_eq!(fixed.image,dir.join("items/w/br1.png"));
    assert_eq!(fixed.frame.as_deref(),Some("default.4"));
    assert_eq!(fixed.frames,Some(dir.join("items/w/br1.frames")));
    assert_eq!(fixed.offset,serde_json::json!([0.125,0]));
    assert_eq!(fixed.source,"animationCustom");
  }

  #[test]
  fn default_state_image_overrides_the_part_image() {
    let dir=fixture("state-over-part",&[
      ("items/w/r.activeitem",r#"{"animation":"r.animation"}"#),
      ("items/w/r.animation",r#"{"animatedParts":{"stateTypes":{"firing":{"default":"off"}},"parts":{"gun":{"properties":{"image":"rifle.png"},"partStates":{"firing":{"off":{"properties":{"image":"rifle.png:default.4"}},"fire":{"properties":{"image":"rifle.png:fire.1"}}}}}}}}"#),
      ("items/w/rifle.png","png"),
    ]);
    let item=dir.join("items/w/r.activeitem");
    let json=parse_jsonc(&fs::read_to_string(&item).unwrap()).unwrap();
    let fixed=super::resolve_fixed_item(&dir,&item,&json).expect("fixed item");
    assert_eq!(fixed.image,dir.join("items/w/rifle.png"));
    assert_eq!(fixed.frame.as_deref(),Some("default.4"));
  }

  #[test]
  fn reports_no_offset_source_when_nothing_declares_one() {
    let dir=fixture("no-offset",&[("items/w/x.activeitem",r#"{"animationParts":{"gun":"x.png:idle"}}"#),("items/w/x.png","png")]);
    let item=dir.join("items/w/x.activeitem");
    let json=parse_jsonc(&fs::read_to_string(&item).unwrap()).unwrap();
    let fixed=super::resolve_fixed_item(&dir,&item,&json).expect("fixed item");
    assert_eq!(fixed.frame.as_deref(),Some("idle"));
    assert_eq!(fixed.source,"none");
  }
}
