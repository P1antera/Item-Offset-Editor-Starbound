// 保存编辑结果的两种方式：
// 1. 直接写回原 .activeitem：只替换改动过的那几个值的文本，注释、缩进、键顺序全部原样保留；
// 2. 导出 JSON Patch（.patch）：给原版或别人的物品用，放进自己的 Mod 里即可覆盖。
// Patch 语义参照 OpenStarbound 的 StarJsonPatch.cpp：add 对对象是“设置键”（已存在则覆盖），
// replace 等于先 remove 再 add（目标必须存在），remove 目标必须存在。
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::{fs, path::{Path, PathBuf}};

use crate::parse_jsonc;

/// 一处修改：`path` 由对象键（字符串）和数组下标（数字）组成；`value` 为 null 表示删除该键。
#[derive(Debug, Clone, Deserialize)]
pub struct Edit { pub path: Vec<Value>, pub value: Option<Value> }

#[derive(Debug, Clone, PartialEq)]
enum Seg { Key(String), Index(usize) }

fn segments(path: &[Value]) -> Result<Vec<Seg>, String> {
  path.iter().map(|segment| match segment {
    Value::String(key) => Ok(Seg::Key(key.clone())),
    Value::Number(n) => n.as_u64().map(|i| Seg::Index(i as usize)).ok_or_else(|| format!("无效的数组下标：{n}")),
    other => Err(format!("无效的路径片段：{other}")),
  }).collect()
}

// ---------------------------------------------------------------------------
// 带位置的 JSONC 解析：只记录每个值在原文中的字节区间，供原位替换使用。

#[derive(Debug)]
enum Node { Object { start: usize, end: usize, members: Vec<Member> }, Array { start: usize, end: usize, items: Vec<Node> }, Scalar { start: usize, end: usize } }
#[derive(Debug)]
struct Member { key: String, key_start: usize, key_end: usize, value: Node }

impl Node {
  fn start(&self) -> usize { match self { Node::Object { start, .. } | Node::Array { start, .. } | Node::Scalar { start, .. } => *start } }
  fn end(&self) -> usize { match self { Node::Object { end, .. } | Node::Array { end, .. } | Node::Scalar { end, .. } => *end } }
}

struct Spans<'a> { text: &'a [u8], pos: usize }

impl<'a> Spans<'a> {
  fn skip_trivia(&mut self) {
    loop {
      while self.pos < self.text.len() && (self.text[self.pos] as char).is_ascii_whitespace() { self.pos += 1; }
      if self.text[self.pos..].starts_with(b"\xEF\xBB\xBF") { self.pos += 3; continue; }
      if self.text[self.pos..].starts_with(b"//") { while self.pos < self.text.len() && self.text[self.pos] != b'\n' && self.text[self.pos] != b'\r' { self.pos += 1; } continue; }
      if self.text[self.pos..].starts_with(b"/*") {
        self.pos += 2;
        while self.pos < self.text.len() && !self.text[self.pos..].starts_with(b"*/") { self.pos += 1; }
        self.pos = (self.pos + 2).min(self.text.len());
        continue;
      }
      break;
    }
  }
  fn fail<T>(&self, what: &str) -> Result<T, String> { Err(format!("JSON 结构解析失败（字节 {}）：{what}", self.pos)) }
  fn string_end(&mut self) -> Result<usize, String> {
    // 调用时 pos 指向开头引号；返回结束引号之后的位置。字符串内允许原始换行（Starbound 的扩展）。
    self.pos += 1;
    while self.pos < self.text.len() {
      match self.text[self.pos] { b'\\' => self.pos += 2, b'"' => { self.pos += 1; return Ok(self.pos); } _ => self.pos += 1 }
    }
    self.fail("字符串没有结束")
  }
  fn value(&mut self) -> Result<Node, String> {
    self.skip_trivia();
    let start = self.pos;
    match self.text.get(self.pos) {
      Some(b'{') => {
        self.pos += 1; let mut members = Vec::new();
        loop {
          self.skip_trivia();
          match self.text.get(self.pos) {
            Some(b'}') => { self.pos += 1; break; }
            Some(b',') => { self.pos += 1; continue; }
            Some(b'"') => {
              let key_start = self.pos; let key_end = self.string_end()?;
              let raw = std::str::from_utf8(&self.text[key_start..key_end]).map_err(|e| e.to_string())?;
              let key: String = serde_json::from_str(raw).unwrap_or_else(|_| raw.trim_matches('"').to_string());
              self.skip_trivia();
              if self.text.get(self.pos) != Some(&b':') { return self.fail("缺少冒号"); }
              self.pos += 1;
              let value = self.value()?;
              members.push(Member { key, key_start, key_end, value });
            }
            _ => return self.fail("对象里出现了意外字符"),
          }
        }
        Ok(Node::Object { start, end: self.pos, members })
      }
      Some(b'[') => {
        self.pos += 1; let mut items = Vec::new();
        loop {
          self.skip_trivia();
          match self.text.get(self.pos) {
            Some(b']') => { self.pos += 1; break; }
            Some(b',') => { self.pos += 1; continue; }
            Some(_) => items.push(self.value()?),
            None => return self.fail("数组没有结束"),
          }
        }
        Ok(Node::Array { start, end: self.pos, items })
      }
      Some(b'"') => { let end = self.string_end()?; Ok(Node::Scalar { start, end }) }
      Some(_) => {
        while self.pos < self.text.len() && !matches!(self.text[self.pos], b',' | b'}' | b']' | b'/') && !(self.text[self.pos] as char).is_ascii_whitespace() { self.pos += 1; }
        if self.pos == start { return self.fail("缺少值"); }
        Ok(Node::Scalar { start, end: self.pos })
      }
      None => self.fail("文件意外结束"),
    }
  }
}

fn parse_spans(text: &str) -> Result<Node, String> { Spans { text: text.as_bytes(), pos: 0 }.value() }

enum Lookup<'n> { Found(&'n Node, Option<(&'n Node, usize)>), Missing(&'n Node, usize) }

/// 沿路径往下找。Found 附带父对象与成员序号（父为对象时）；Missing 给出最深的已存在节点与缺失片段的序号。
fn lookup<'n>(root: &'n Node, path: &[Seg]) -> Lookup<'n> {
  let mut node = root; let mut parent = None;
  for (depth, seg) in path.iter().enumerate() {
    let next = match (node, seg) {
      // 重复键时游戏取最后一个，这里保持一致。
      (Node::Object { members, .. }, Seg::Key(key)) => members.iter().enumerate().rev().find(|(_, m)| &m.key == key).map(|(i, m)| (&m.value, Some((node, i)))),
      (Node::Array { items, .. }, Seg::Index(i)) => items.get(*i).map(|child| (child, None)),
      _ => None,
    };
    match next { Some((child, p)) => { node = child; parent = p; } None => return Lookup::Missing(node, depth) }
  }
  Lookup::Found(node, parent)
}

// ---------------------------------------------------------------------------
// 文本格式：尽量跟原文件一致（换行符、缩进单位、"key" : value 的冒号写法）。

struct Style { newline: &'static str, indent_unit: String }

fn detect_style(text: &str) -> Style {
  let newline = if text.contains("\r\n") { "\r\n" } else { "\n" };
  let indent_unit = text.lines().map(|line| line.chars().take_while(|c| *c == ' ' || *c == '\t').collect::<String>()).find(|ws| !ws.is_empty()).unwrap_or_else(|| "  ".into());
  Style { newline, indent_unit }
}

fn line_start(text: &str, at: usize) -> usize { text[..at].rfind('\n').map(|i| i + 1).unwrap_or(0) }
fn line_indent(text: &str, at: usize) -> String { text[line_start(text, at)..].chars().take_while(|c| *c == ' ' || *c == '\t').collect() }
fn starts_line(text: &str, at: usize) -> bool { text[line_start(text, at)..at].trim().is_empty() }

/// 数值、字符串和短数组写成一行；对象按原文件缩进展开。
fn format_value(value: &Value, indent: &str, style: &Style, colon: &str) -> String {
  match value {
    Value::Array(items) => format!("[{}]", items.iter().map(|v| format_value(v, indent, style, colon)).collect::<Vec<_>>().join(", ")),
    Value::Object(map) if map.is_empty() => "{}".into(),
    Value::Object(map) => {
      let inner = format!("{indent}{}", style.indent_unit);
      let body = map.iter().map(|(k, v)| format!("{inner}{}{colon}{}", Value::String(k.clone()), format_value(v, &inner, style, colon))).collect::<Vec<_>>().join(&format!(",{}", style.newline));
      format!("{{{nl}{body}{nl}{indent}}}", nl = style.newline)
    }
    other => other.to_string(),
  }
}

fn colon_style(text: &str, members: &[Member]) -> String {
  members.iter().map(|m| &text[m.key_end..m.value.start()]).find(|between| !between.contains('\n') && !between.contains('/')).map(str::to_string).unwrap_or_else(|| " : ".into())
}

fn nest(rest: &[Seg], value: Value) -> Result<Value, String> {
  rest.iter().rev().try_fold(value, |inner, seg| match seg {
    Seg::Key(key) => { let mut map = Map::new(); map.insert(key.clone(), inner); Ok(Value::Object(map)) }
    Seg::Index(_) => Err("不能在不存在的数组里新增元素".to_string()),
  })
}

/// pos 之后（跳过空白与注释）若紧跟逗号，返回逗号之后的位置。
fn after_comma(text: &str, pos: usize) -> Option<usize> {
  let mut spans = Spans { text: text.as_bytes(), pos }; spans.skip_trivia();
  (text.as_bytes().get(spans.pos) == Some(&b',')).then_some(spans.pos + 1)
}

/// pos 到行尾只有可选的逗号、空白和 // 注释时，返回下一行开头的位置。
fn line_tail(text: &str, pos: usize) -> Option<usize> {
  let end = text[pos..].find('\n').map(|i| pos + i + 1).unwrap_or(text.len());
  let rest = text[pos..end].trim();
  let rest = rest.strip_prefix(',').unwrap_or(rest).trim_start();
  (rest.is_empty() || rest.starts_with("//")).then_some(end)
}

/// 删除对象成员时要去掉的字节区间（从后往前排列）：成员本身，以及按语法位置找到的一个分隔逗号。
/// 成员独占一行时连同它的行尾注释和换行一起删；逗号单独成行时整行删；其余注释全部保留。
fn removal_ranges(text: &str, members: &[Member], index: usize) -> Vec<std::ops::Range<usize>> {
  let member = &members[index];
  let own_line = if starts_line(text, member.key_start) { line_tail(text, member.value.end()) } else { None };
  let mut member_range = match own_line { Some(tail) => line_start(text, member.key_start)..tail, None => member.key_start..member.value.end() };
  let whole_line = |comma: usize| { let start = line_start(text, comma); let end = text[comma..].find('\n').map(|i| comma + i + 1).unwrap_or(text.len()); (text[start..end].trim() == ",").then_some(start..end) };
  let comma_range = match after_comma(text, member.value.end()) {
    Some(after) if after - 1 < member_range.end => None,
    Some(after) => {
      let comma = after - 1;
      if let Some(line) = whole_line(comma) { Some(line) }
      else if own_line.is_none() { member_range.end = after + text[after..].len() - text[after..].trim_start_matches([' ', '\t']).len(); None }
      else { Some(comma..after) }
    }
    None if index > 0 => after_comma(text, members[index - 1].value.end()).map(|after| {
      let comma = after - 1;
      if let Some(line) = whole_line(comma) { line }
      else if own_line.is_none() && text[after..member.key_start].trim().is_empty() { member_range.start = comma; comma..comma }
      else { comma..after }
    }),
    None => None,
  };
  let mut ranges = vec![member_range];
  if let Some(range) = comma_range.filter(|r| !r.is_empty()) { ranges.push(range); }
  ranges.sort_by(|a, b| b.start.cmp(&a.start));
  ranges
}

fn splice(text: &mut String, start: usize, end: usize, with: &str) { text.replace_range(start..end, with); }

/// 在原文上做一处修改，返回是否真的改了文本。
fn apply_text_edit(text: &mut String, edit: &Edit) -> Result<bool, String> {
  let path = segments(&edit.path)?;
  if path.is_empty() { return Err("不能替换整个文件".into()); }
  let style = detect_style(text);
  let root = parse_spans(text)?;
  match (lookup(&root, &path), &edit.value) {
    (Lookup::Found(node, _), Some(value)) => {
      let indent = line_indent(text, node.start());
      let colon = match &root { Node::Object { members, .. } => colon_style(text, members), _ => " : ".into() };
      let (start, end) = (node.start(), node.end());
      splice(text, start, end, &format_value(value, &indent, &style, &colon));
      Ok(true)
    }
    (Lookup::Found(_, None), None) => Err("只能删除对象里的键".into()),
    (Lookup::Found(_, Some((Node::Object { start: obj_start, end: obj_end, members }, index))), None) => {
      let ranges = removal_ranges(text, members, index);
      // 对象里只剩这一个键、且除了它没有别的内容（没有注释）时，直接收成 {}。
      let interior_left = { let mut rest = text[obj_start + 1..obj_end - 1].to_string(); for r in &ranges { rest.replace_range(r.start - obj_start - 1..r.end - obj_start - 1, ""); } rest };
      if members.len() == 1 && interior_left.trim().is_empty() { splice(text, obj_start + 1, obj_end - 1, ""); return Ok(true); }
      for range in ranges { splice(text, range.start, range.end, ""); }
      Ok(true)
    }
    (Lookup::Found(..), None) => Err("只能删除对象里的键".into()),
    (Lookup::Missing(..), None) => Ok(false),
    (Lookup::Missing(Node::Object { start: obj_start, end: obj_end, members }, depth), Some(value)) => {
      let Seg::Key(key) = &path[depth] else { return Err("不能在不存在的数组里新增元素".into()) };
      let nested = nest(&path[depth + 1..], value.clone())?;
      let colon = if members.is_empty() { match &root { Node::Object { members, .. } => colon_style(text, members), _ => " : ".into() } } else { colon_style(text, members) };
      let key_text = Value::String(key.clone()).to_string();
      match members.last() {
        Some(last) if starts_line(text, last.key_start) => {
          // 多行对象：在最后一个成员的值后补逗号，新成员另起一行，缩进与之对齐。
          let indent = line_indent(text, last.key_start);
          let member = format!("{}{indent}{key_text}{colon}{}", style.newline, format_value(&nested, &indent, &style, &colon));
          let after = last.value.end();
          let line_end = text[after..].find(['\n', '\r']).map(|i| after + i).unwrap_or(text.len());
          let rest = text[after..line_end].trim();
          let insert_at = if rest.is_empty() || rest.starts_with("//") { line_end } else { after };
          text.insert_str(insert_at, &member);
          text.insert(after, ',');
        }
        Some(last) => {
          let after = last.value.end();
          text.insert_str(after, &format!(", {key_text}{colon}{}", format_value(&nested, &line_indent(text, after), &style, &colon)));
        }
        None => {
          let multiline = text[*obj_start..*obj_end].contains('\n');
          let base = line_indent(text, *obj_start);
          let replacement = if multiline {
            let indent = format!("{base}{}", style.indent_unit);
            format!("{{{nl}{indent}{key_text}{colon}{}{nl}{base}}}", format_value(&nested, &indent, &style, &colon), nl = style.newline)
          } else { format!("{{{key_text}{colon}{}}}", format_value(&nested, &base, &style, &colon)) };
          splice(text, *obj_start, *obj_end, &replacement);
        }
      }
      Ok(true)
    }
    (Lookup::Missing(..), Some(_)) => Err("路径中途遇到的不是对象，无法新增".into()),
  }
}

// ---------------------------------------------------------------------------
// 值层面的同一套修改：既用来校验写回结果，也用来生成 Patch。

fn pointer(path: &[Seg]) -> String {
  path.iter().map(|seg| match seg { Seg::Key(k) => format!("/{}", k.replace('~', "~0").replace('/', "~1")), Seg::Index(i) => format!("/{i}") }).collect()
}

fn child_mut<'v>(value: &'v mut Value, seg: &Seg) -> Option<&'v mut Value> {
  match (value, seg) { (Value::Object(map), Seg::Key(k)) => map.get_mut(k), (Value::Array(items), Seg::Index(i)) => items.get_mut(*i), _ => None }
}

/// 把修改应用到 `doc` 上，并返回等价的 Patch 操作（无变化时为 None）。
fn apply_value_edit(doc: &mut Value, edit: &Edit) -> Result<Option<Value>, String> {
  let path = segments(&edit.path)?;
  let Some((last, parents)) = path.split_last() else { return Err("不能替换整个文件".into()) };
  let mut node = &mut *doc;
  for (depth, seg) in parents.iter().enumerate() {
    if child_mut(node, seg).is_none() {
      let Some(value) = edit.value.clone() else { return Ok(None) };
      let Seg::Key(key) = seg else { return Err("不能在不存在的数组里新增元素".into()) };
      let Value::Object(map) = node else { return Err("路径中途遇到的不是对象，无法新增".into()) };
      let nested = nest(&path[depth + 1..], value)?;
      map.insert(key.clone(), nested.clone());
      return Ok(Some(json!({"op": "add", "path": pointer(&path[..=depth]), "value": nested})));
    }
    node = child_mut(node, seg).unwrap();
  }
  match (node, last, edit.value.clone()) {
    (Value::Object(map), Seg::Key(key), Some(value)) => {
      let op = if map.contains_key(key) { "replace" } else { "add" };
      if map.get(key) == Some(&value) { return Ok(None); }
      map.insert(key.clone(), value.clone());
      Ok(Some(json!({"op": op, "path": pointer(&path), "value": value})))
    }
    (Value::Object(map), Seg::Key(key), None) => Ok(map.remove(key).map(|_| json!({"op": "remove", "path": pointer(&path)}))),
    (Value::Array(items), Seg::Index(i), Some(value)) if *i < items.len() => {
      if items[*i] == value { return Ok(None); }
      items[*i] = value.clone();
      Ok(Some(json!({"op": "replace", "path": pointer(&path), "value": value})))
    }
    _ => Err(format!("无法修改 {}", pointer(&path))),
  }
}

/// 在原文上依次执行修改，并用值层面的结果复核：两者不一致就拒绝保存。
pub fn rewrite(raw: &str, edits: &[Edit]) -> Result<(String, usize), String> {
  let mut text = raw.to_string();
  let mut expected = parse_jsonc(raw).map_err(|e| format!("ActiveItem JSON 无效：{e}"))?;
  let mut changed = 0;
  for edit in edits {
    if apply_value_edit(&mut expected, edit)?.is_some() { apply_text_edit(&mut text, edit)?; changed += 1; }
  }
  let actual = parse_jsonc(&text).map_err(|e| format!("改写后的文件无法解析，已放弃保存：{e}"))?;
  if actual != expected { return Err("改写结果与预期不一致，已放弃保存，原文件未改动".into()); }
  Ok((text, changed))
}

pub fn patch_ops(raw: &str, edits: &[Edit]) -> Result<Vec<Value>, String> {
  let mut doc = parse_jsonc(raw).map_err(|e| format!("ActiveItem JSON 无效：{e}"))?;
  let mut ops = Vec::new();
  for edit in edits { if let Some(op) = apply_value_edit(&mut doc, edit)? { ops.push(op); } }
  Ok(ops)
}

/// 资源在游戏里的虚拟路径（如 /items/active/weapons/foo/foo.activeitem），Patch 必须放在 Mod 里同样的位置。
pub fn asset_path(file: &Path, game_root: &Path) -> Option<String> {
  let packed = game_root.join("assets").join("packed");
  let base = file.ancestors().skip(1).find(|dir| {
    *dir == packed.as_path() || dir.join("_metadata").is_file() || dir.join(".metadata").is_file() || dir.join("items").is_dir() && file.starts_with(dir.join("items"))
  })?;
  let relative = file.strip_prefix(base).ok()?;
  Some(format!("/{}", relative.components().map(|c| c.as_os_str().to_string_lossy()).collect::<Vec<_>>().join("/")))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SaveResult { changed: usize, backup: Option<String>, existing_backup: Option<String> }

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ExportResult { file: String, ops: usize, asset_path: Option<String> }

#[tauri::command]
pub fn save_activeitem(path: String, edits: Vec<Edit>, backup: Option<bool>) -> Result<SaveResult, String> {
  let file = PathBuf::from(&path);
  let raw = fs::read_to_string(&file).map_err(|e| format!("无法读取 ActiveItem：{e}"))?;
  let (text, changed) = rewrite(&raw, &edits)?;
  if changed == 0 { return Ok(SaveResult { changed, backup: None, existing_backup: None }); }
  // 备份是可选的（前端勾选后才传 backup=true）。已有 .bak 时不覆盖：它保存的是第一次勾选备份并写回之前的文件（之前未勾选时的写回已包含在内）。
  let mut backup_name = file.as_os_str().to_os_string(); backup_name.push(".bak");
  let backup_path = PathBuf::from(backup_name);
  let (made_backup, existing_backup) = if !backup.unwrap_or(false) { (None, None) }
    else if backup_path.exists() { (None, Some(backup_path.to_string_lossy().to_string())) }
    else { fs::copy(&file, &backup_path).map_err(|e| format!("无法创建备份：{e}"))?; (Some(backup_path.to_string_lossy().to_string()), None) };
  let mut temp_name = file.as_os_str().to_os_string(); temp_name.push(".saving");
  let temp = PathBuf::from(temp_name);
  fs::write(&temp, text).map_err(|e| format!("无法写入文件：{e}"))?;
  fs::rename(&temp, &file).map_err(|e| { let _ = fs::remove_file(&temp); format!("无法替换原文件：{e}") })?;
  Ok(SaveResult { changed, backup: made_backup, existing_backup })
}

#[tauri::command]
pub fn export_patch(path: String, root: String, edits: Vec<Edit>) -> Result<Option<ExportResult>, String> {
  let file = PathBuf::from(&path);
  let raw = fs::read_to_string(&file).map_err(|e| format!("无法读取 ActiveItem：{e}"))?;
  let ops = patch_ops(&raw, &edits)?;
  if ops.is_empty() { return Err("没有改动，不需要导出 Patch".into()); }
  let name = format!("{}.patch", file.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| "item.activeitem".into()));
  let Some(target) = rfd::FileDialog::new().set_title("导出 JSON Patch").set_file_name(&name).add_filter("Starbound Patch", &["patch"]).save_file() else { return Ok(None) };
  let body = serde_json::to_string_pretty(&ops).map_err(|e| e.to_string())?;
  fs::write(&target, body + "\n").map_err(|e| format!("无法写入 Patch：{e}"))?;
  Ok(Some(ExportResult { file: target.to_string_lossy().to_string(), ops: ops.len(), asset_path: asset_path(&file, Path::new(&root)).map(|p| format!("{p}.patch")) }))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn edit(path: Value, value: Option<Value>) -> Edit { Edit { path: path.as_array().unwrap().clone(), value } }

  const SAMPLE: &str = "{\r\n  \"itemName\" : \"testgun\",\r\n  // 注释要留着\r\n  \"baseOffset\" : [0.5, 0.25], /* 行尾块注释 */\r\n  \"primaryAbility\" : {\r\n    \"stances\" : {\r\n      \"idle\" : {\r\n        \"armRotation\" : -90,\r\n        \"weaponRotation\" : 0, // 尾注释\r\n        \"weaponOffset\" : [0, 0],\r\n        \"frontArmFrame\" : \"run.2\"\r\n      },\r\n      \"fire\" : { \"armRotation\" : 3 }\r\n    }\r\n  },\r\n  \"description\" : \"raw\r\nnewline // not a comment\"\r\n}\r\n";

  #[test]
  fn replaces_values_and_keeps_comments() {
    let (text, changed) = rewrite(SAMPLE, &[
      edit(json!(["baseOffset"]), Some(json!([1.125, -0.5]))),
      edit(json!(["primaryAbility", "stances", "idle", "armRotation"]), Some(json!(-75))),
    ]).unwrap();
    assert_eq!(changed, 2);
    assert!(text.contains("\"baseOffset\" : [1.125, -0.5], /* 行尾块注释 */"));
    assert!(text.contains("\"armRotation\" : -75,"));
    assert!(text.contains("// 注释要留着") && text.contains("// 尾注释") && text.contains("newline // not a comment"));
    assert_eq!(text.len() - SAMPLE.len(), "[1.125, -0.5]".len() - "[0.5, 0.25]".len());
  }

  #[test]
  fn adds_missing_keys_in_multiline_and_inline_objects() {
    let (text, _) = rewrite(SAMPLE, &[
      edit(json!(["primaryAbility", "stances", "idle", "backArmFrame"]), Some(json!("rotation"))),
      edit(json!(["primaryAbility", "stances", "fire", "weaponOffset"]), Some(json!([0.375, 0]))),
    ]).unwrap();
    assert!(text.contains("\"frontArmFrame\" : \"run.2\",\r\n        \"backArmFrame\" : \"rotation\"\r\n      },"), "{text}");
    assert!(text.contains("{ \"armRotation\" : 3, \"weaponOffset\" : [0.375, 0] }"), "{text}");
  }

  #[test]
  fn adds_after_trailing_line_comment() {
    let raw = "{\n  \"a\" : 1, // one\n  \"b\" : 2 // two\n}";
    let (text, _) = rewrite(raw, &[edit(json!(["c"]), Some(json!(3)))]).unwrap();
    assert_eq!(text, "{\n  \"a\" : 1, // one\n  \"b\" : 2, // two\n  \"c\" : 3\n}");
  }

  #[test]
  fn creates_nested_animation_custom() {
    let (text, _) = rewrite(SAMPLE, &[edit(json!(["animationCustom", "animatedParts", "parts", "middle", "properties", "offset"]), Some(json!([1, 2])))]).unwrap();
    let value = parse_jsonc(&text).unwrap();
    assert_eq!(value.pointer("/animationCustom/animatedParts/parts/middle/properties/offset"), Some(&json!([1, 2])));
    assert!(text.contains("\r\n  \"animationCustom\" : {\r\n    \"animatedParts\" : {"), "{text}");
  }

  #[test]
  fn removes_keys_from_any_position() {
    for key in ["armRotation", "weaponOffset", "frontArmFrame"] {
      let (text, _) = rewrite(SAMPLE, &[edit(json!(["primaryAbility", "stances", "idle", key]), None)]).unwrap();
      assert!(parse_jsonc(&text).unwrap().pointer(&format!("/primaryAbility/stances/idle/{key}")).is_none());
    }
    let (text, _) = rewrite(SAMPLE, &[edit(json!(["primaryAbility", "stances", "fire", "armRotation"]), None)]).unwrap();
    assert!(text.contains("\"fire\" : {}"));
    let commented = "{\n  \"idle\" : {\n    // idle stance note\n    \"frontArmFrame\" : \"run.2\"\n  }\n}";
    let (text, _) = rewrite(commented, &[edit(json!(["idle", "frontArmFrame"]), None)]).unwrap();
    assert_eq!(text, "{\n  \"idle\" : {\n    // idle stance note\n  }\n}");
    let leading_comma = "{\n  \"frontArmFrame\" : \"run.2\"\n  ,\n  \"armRotation\" : 0\n}";
    let (text, _) = rewrite(leading_comma, &[edit(json!(["frontArmFrame"]), None)]).unwrap();
    assert_eq!(text, "{\n  \"armRotation\" : 0\n}");
    let (text, _) = rewrite(leading_comma, &[edit(json!(["armRotation"]), None)]).unwrap();
    assert_eq!(text, "{\n  \"frontArmFrame\" : \"run.2\"\n}");
    let inline_last = "{ \"a\" : 1, \"b\" : 2 }";
    let (text, _) = rewrite(inline_last, &[edit(json!(["b"]), None)]).unwrap();
    assert_eq!(text, "{ \"a\" : 1 }");
  }

  #[test]
  fn removing_a_key_keeps_comments_about_its_neighbours() {
    let raw = "{\n  \"a\" : 1, // about a\n  \"frontArmFrame\" : \"run.2\", // about frame\n  // explains b\n  \"b\" : 2\n}";
    let (text, _) = rewrite(raw, &[edit(json!(["frontArmFrame"]), None)]).unwrap();
    assert_eq!(text, "{\n  \"a\" : 1, // about a\n  // explains b\n  \"b\" : 2\n}");
    let (text, _) = rewrite(raw, &[edit(json!(["b"]), None)]).unwrap();
    assert_eq!(text, "{\n  \"a\" : 1, // about a\n  \"frontArmFrame\" : \"run.2\" // about frame\n  // explains b\n}");
    let inline = "{ \"a\" : 1, /* keep */ \"b\" : 2, \"c\" : 3 }";
    let (text, _) = rewrite(inline, &[edit(json!(["b"]), None)]).unwrap();
    assert_eq!(text, "{ \"a\" : 1, /* keep */ \"c\" : 3 }");
  }

  #[test]
  fn unchanged_values_leave_file_identical() {
    let (text, changed) = rewrite(SAMPLE, &[edit(json!(["baseOffset"]), Some(json!([0.5, 0.25]))), edit(json!(["nothing"]), None)]).unwrap();
    assert_eq!((text.as_str(), changed), (SAMPLE, 0));
  }

  #[test]
  fn builds_starbound_patch_operations() {
    let ops = patch_ops(SAMPLE, &[
      edit(json!(["primaryAbility", "stances", "idle", "weaponOffset"]), Some(json!([0.125, 0]))),
      edit(json!(["primaryAbility", "stances", "idle", "backArmFrame"]), Some(json!("run.3"))),
      edit(json!(["primaryAbility", "stances", "idle", "frontArmFrame"]), None),
      edit(json!(["animationCustom", "animatedParts", "parts", "a/b", "properties", "offset"]), Some(json!([1, 0]))),
      edit(json!(["animationCustom", "animatedParts", "parts", "a/b", "properties", "zLevel"]), Some(json!(2))),
    ]).unwrap();
    assert_eq!(ops, vec![
      json!({"op": "replace", "path": "/primaryAbility/stances/idle/weaponOffset", "value": [0.125, 0]}),
      json!({"op": "add", "path": "/primaryAbility/stances/idle/backArmFrame", "value": "run.3"}),
      json!({"op": "remove", "path": "/primaryAbility/stances/idle/frontArmFrame"}),
      json!({"op": "add", "path": "/animationCustom", "value": {"animatedParts": {"parts": {"a/b": {"properties": {"offset": [1, 0]}}}}}}),
      json!({"op": "add", "path": "/animationCustom/animatedParts/parts/a~1b/properties/zLevel", "value": 2}),
    ]);
  }

  #[test]
  fn edits_inside_arrays() {
    let raw = "{\"abilities\" : [ {\"stances\" : {\"idle\" : {\"armRotation\" : 1}}} ]}";
    let (text, _) = rewrite(raw, &[edit(json!(["abilities", 0, "stances", "idle", "armRotation"]), Some(json!(5)))]).unwrap();
    assert_eq!(text, raw.replace(": 1}", ": 5}"));
  }

  #[test]
  fn finds_asset_path_inside_mod_and_packed() {
    let dir = std::env::temp_dir().join(format!("sbpe-asset-{}", std::process::id()));
    let item = dir.join("mymod/items/active/weapons/gun/gun.activeitem");
    fs::create_dir_all(item.parent().unwrap()).unwrap();
    fs::write(&item, "{}").unwrap();
    assert_eq!(asset_path(&item, &dir.join("game")).as_deref(), Some("/items/active/weapons/gun/gun.activeitem"));
    let packed = dir.join("game/assets/packed/items/x.activeitem");
    assert_eq!(asset_path(&packed, &dir.join("game")).as_deref(), Some("/items/x.activeitem"));
    let _ = fs::remove_dir_all(dir);
  }

  #[test]
  fn backup_is_opt_in_and_never_overwritten() {
    let dir = std::env::temp_dir().join(format!("pose-editor-backup-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir); fs::create_dir_all(&dir).unwrap();
    let file = dir.join("gun.activeitem"); let bak = dir.join("gun.activeitem.bak");
    let path = file.to_string_lossy().to_string();
    fs::write(&file, SAMPLE).unwrap();
    let r = save_activeitem(path.clone(), vec![edit(json!(["baseOffset"]), Some(json!([1, 1])))], None).unwrap();
    assert!(r.backup.is_none() && !bak.exists());
    let r = save_activeitem(path.clone(), vec![edit(json!(["baseOffset"]), Some(json!([2, 2])))], Some(true)).unwrap();
    assert!(r.backup.is_some() && bak.exists());
    let first = fs::read_to_string(&bak).unwrap();
    let r = save_activeitem(path, vec![edit(json!(["baseOffset"]), Some(json!([3, 3])))], Some(true)).unwrap();
    assert!(r.backup.is_none() && r.existing_backup.is_some());
    assert_eq!(fs::read_to_string(&bak).unwrap(), first);
    let _ = fs::remove_dir_all(&dir);
  }

  // 物品信息（显示名称、描述、稀有度）：Unicode、换行和 ^color; 代码写回后重新读取必须原样还原，
  // itemName、其他字段和注释保持不变；Patch 只针对改过的字段，没有的键用 add。
  #[test]
  fn item_information_round_trips_unicode_newlines_and_color_codes() {
    let source = "{\n  \"itemName\" : \"at_ext_br1\", // 物品 ID 不动\n  \"rarity\" : \"rare\",\n  \"shortdescription\" : \"^orange;Ext BR-1^reset;\",\n  \"description\" : \"old\nraw line\",\n  \"twoHanded\" : true\n}\n";
    let name = "^cyan;新名字^reset; ✦";
    let description = "第一行\n^yellow;Second \"line\"^reset; ★\ttab";
    let edits = [
      edit(json!(["shortdescription"]), Some(json!(name))),
      edit(json!(["description"]), Some(json!(description))),
    ];
    let (text, changed) = rewrite(source, &edits).unwrap();
    assert_eq!(changed, 2);
    assert!(text.contains("// 物品 ID 不动") && text.contains("\"rarity\" : \"rare\""));
    let reopened = parse_jsonc(&text).unwrap();
    assert_eq!(reopened["shortdescription"], name);
    assert_eq!(reopened["description"], description);
    assert_eq!((reopened["itemName"].as_str(), reopened["rarity"].as_str(), reopened["twoHanded"].as_bool()), (Some("at_ext_br1"), Some("rare"), Some(true)));

    // 清空已有值保存为 ""；原本缺的键被加上。
    let (text, _) = rewrite(&text, &[edit(json!(["shortdescription"]), Some(json!(""))), edit(json!(["price"]), None)]).unwrap();
    assert_eq!(parse_jsonc(&text).unwrap()["shortdescription"], "");
    let missing = "{\n  \"itemName\" : \"plain\"\n}\n";
    let (text, _) = rewrite(missing, &[edit(json!(["description"]), Some(json!(description))), edit(json!(["rarity"]), Some(json!("Legendary")))]).unwrap();
    let reopened = parse_jsonc(&text).unwrap();
    assert_eq!((reopened["description"].as_str(), reopened["rarity"].as_str(), reopened["itemName"].as_str()), (Some(description), Some("Legendary"), Some("plain")));

    let ops = patch_ops(source, &[edit(json!(["description"]), Some(json!(description))), edit(json!(["category"]), Some(json!("assaultRifle")))]).unwrap();
    assert_eq!(ops, vec![
      json!({"op": "replace", "path": "/description", "value": description}),
      json!({"op": "add", "path": "/category", "value": "assaultRifle"}),
    ]);
  }
}
