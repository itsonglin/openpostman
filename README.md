# OpenPostman

一个用 Rust + [egui](https://github.com/emilk/egui) 编写的 Postman 风格 HTTP 客户端桌面应用，单文件可执行、启动快、无外部运行时依赖。

![Rust](https://img.shields.io/badge/Rust-2021-orange)
![egui](https://img.shields.io/badge/egui-0.29-blue)

## 功能特性

### 请求编辑
- 多标签页请求，支持 `GET` / `POST` / `PUT` / `DELETE` 方法
- 地址栏与 `Params` 查询参数联动：输入 key / value 自动拼接到 URL，URL 变化反向同步到参数表
- `Params` 支持 **Key-Value 表格** 与 **Bulk Edit** 两种编辑方式：批量文本中 `key:value` 启用、`//key:value` 注释禁用
- 请求头（Headers）键值表、授权（Authorization）面板
- 请求体支持 `none` / `form-data` / `x-www-form-urlencoded` / `raw`（JSON、Text、JavaScript、XML、HTML）/ `binary`
- 左侧栏可收起/展开，拖拽分隔条调整宽度
- 快捷键：`Ctrl+T` 新建标签页，`Ctrl+Enter` 发送请求

### 响应查看
- 状态码、耗时、响应大小一行展示，状态按 2xx / 3xx / 4xx 着色
- `Body` / `Cookies` / `Headers` / `Test Results` 分区标签
- Body 支持 `Pretty` / `Raw` / `Preview` 三种视图（分段按钮切换）
- `Pretty` 视图下提供 content-type 下拉（JSON / XML / HTML / Text / Auto）与 `Wrap Line` 换行开关，JSON 带语法高亮与行号
- 响应内容与请求参数区均支持细滚动条

### 历史记录与持久化
- 每次请求自动记录到本地历史（`%APPDATA%\open_postman\history.json`）
- 历史记录按日期分组，支持筛选搜索、单条删除、清空确认及右键/更多菜单操作
- 点击历史条目可还原当时的请求与响应

## 构建

### 依赖
- Rust 工具链（stable，推荐使用 GNU 或 MSVC 目标，需支持 `rustc 1.80+`）
- Windows 下链接静态 CRT 可生成不依赖运行库的单文件 exe

### 编译

```bash
# 常规构建
cargo build --release

# Windows GNU 目标静态链接 CRT（推荐，单文件分发）
RUSTFLAGS="-C target-feature=+crt-static" cargo build --release
```

产物位于 `target/release/open_postman.exe`，运行后窗口默认 1290×800 居中显示。

## 项目结构

```
src/
├── main.rs            # 程序入口与窗口配置
├── app.rs             # 应用状态、主布局与动作分发
├── models.rs          # 请求/响应/历史数据模型与本地持久化
├── http_client.rs     # 基于 ureq 的请求发送与响应解析
├── topbar.rs          # 顶部标签栏与工具栏
├── sidebar.rs         # 左侧历史列表、筛选与菜单
├── request.rs         # 请求编辑区（Params/Headers/Body 等）与参数联动
├── response.rs        # 响应查看区（视图切换、格式化高亮、响应头）
├── response_pane.rs   # Request/Response 可拖动分隔与响应容器
├── statusbar.rs       # 底部状态栏
├── dialog.rs          # 确认弹窗等对话框
├── widgets.rs         # 通用控件（表格、编辑器、滚动条、页签）
├── icons.rs           # 自绘矢量图标
└── theme.rs           # 主题颜色、字体与语法高亮
```

## 说明
- `Collections` 与 `Test Results` 目前为占位内容，尚未实现完整功能。
- Preview 暂不支持渲染响应内容。
- 请求历史存放在当前用户的 `%APPDATA%\open_postman\history.json`，不会上传到任何服务。

## 许可证

本项目采用 [MIT License](./LICENSE)。
