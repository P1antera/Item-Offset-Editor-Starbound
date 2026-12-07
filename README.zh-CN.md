# Starbound Item Pose Editor

[English](README.md) · 简体中文

一款用于预览《星界边境》ActiveItem 持物姿势的 Windows 小工具。你可以在游戏外调整物品在角色手中的位置，将满意的参数写回物品文件，也可以导出为补丁。

![Starbound Item Pose Editor 持物姿势预览](assets/preview.png)

我用 Codex 和 Claude 写了这个工具，起因是做物品时，每调一次偏移都得重新进游戏看效果。项目还在早期阶段，后续可能会根据我自己的需求增加功能，或改进对不同物品的渲染支持。

## 安装与更新

在[最新发布页](https://github.com/P1antera/Item-Offset-Editor-Starbound/releases/latest)的 **Assets** 列表中下载并运行 Windows x64 的 `*-setup.exe`。程序会为当前 Windows 用户安装，无需自行构建。更新时运行同一页面提供的新版安装程序即可，已选的游戏目录等设置会保留。

## 使用

编辑器会在常见 Steam 库中查找 Starbound。如果找不到，请手动选择包含 `assets` 的游戏根目录。编辑器会记住这个位置。

点击“浏览”或将 `.activeitem` 文件拖入窗口即可打开。物品路径栏会列出最近打开的最多八个文件。你可以打开已解包的原版物品，也可以直接打开 Mod 目录里的物品。编辑器会直接读取 Mod 提供的贴图，角色贴图及物品引用的原版资源则从 `assets/packed/` 加载。

如果游戏目录里只有 `assets/packed.pak`，请先在 Starbound 根目录打开 PowerShell，用游戏自带的工具解包：

```powershell
.\win32\asset_unpacker.exe .\assets\packed.pak .\assets\packed
```

选择角色和姿势（stance）。物品有 `idle` 时，编辑器会优先选中它。预览支持固定模板和随机生成的枪械。拖动画布可以瞄准，也可以切换左右朝向，调整偏移和旋转。**偏移值 0.125 对应相应坐标轴上的 1 个游戏像素。**

前臂帧和后臂帧改为下拉框，列出当前角色 `.frames` 里的全部帧名和别名；选「使用默认」就不写这个字段。物品里已有、但当前帧表里没有的帧名会保留，并标为「（自定义）」。编辑器预览静态姿势，依赖 Lua 脚本产生的动态效果仍需进游戏确认。

按 `Ctrl+Z` 撤销，按 `Ctrl+Y` 或 `Ctrl+Shift+Z` 重做。预览工具栏也提供这两个按钮。

在「物品信息」中，可以编辑游戏内显示名称（`shortdescription`）、多行描述（`description`）和稀有度（`rarity`）。这些改动作用于整件物品，切换姿势时仍会保留，可以写回 `.activeitem` 或导出为补丁。物品 ID（`itemName`）为只读。

### 保存与导出

- **写回原文件**只更新改过的值，保留原有注释、键顺序和格式。确认窗口会列出每一项的旧值和新值。可按需勾选生成 `.bak` 备份，默认关闭。首次勾选时，`<名称>.activeitem.bak` 会保存此次写回前的文件内容。以后写回会保留这份备份。如果之前没有勾选就保存过，备份中也会包含那些较早的修改。
- **导出 Patch** 会生成只含本次修改的 Starbound JSON 补丁（`<名称>.activeitem.patch`）。修改原版或其他 Mod 的物品时，可以把补丁放进自己的 Mod，保持与原物品相同的资源目录结构。导出后，编辑器会显示对应路径。

## 从源码构建

安装 Rust（MSVC 工具链）、Node.js 20 或更高版本，以及 Visual Studio 2022 Build Tools 的“使用 C++ 的桌面开发”工作负载。在仓库根目录运行：

```powershell
npm install
npm run installer
```

生成的安装程序位于 `src-tauri/target/release/bundle/nsis/`。
