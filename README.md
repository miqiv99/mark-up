# MarkUp

Markdown to PDF 桌面转换器，基于 Tauri v2 构建。

## 功能

- 拖拽或选择 `.md` 文件
- GitHub 风格 HTML 实时预览
- 导出为 HTML 文件
- 导出为 PDF（通过 Chromium 无头浏览器渲染）
- 支持 A4 / Letter / A3 页面格式，可自定义边距

## 技术栈

- **框架**: Tauri v2 (Rust + WebView)
- **Markdown 解析**: pulldown-cmark
- **PDF 渲染**: chromiumoxide (Chrome DevTools Protocol)

## 开发

### 前置条件

- [Rust](https://rustup.rs/) (rustc + cargo)
- [Node.js](https://nodejs.org/) (npm)
- Windows WebView2 (Win11 自带)

### 安装依赖

```bash
npm install
```

### 启动开发模式

```bash
npx tauri dev
```

### 构建安装包

```bash
npx tauri build
```

构建产物位于 `src-tauri/target/release/bundle/`。

## 项目结构

```
├── src/                    # 前端
│   ├── index.html          # 主页面
│   ├── style.css           # UI 样式
│   └── main.js             # 交互逻辑
└── src-tauri/              # Rust 后端
    ├── src/
    │   ├── main.rs         # 入口
    │   ├── lib.rs          # Tauri 命令
    │   └── markdown.rs     # MD → HTML 转换
    ├── capabilities/       # 插件权限配置
    └── tauri.conf.json     # Tauri 配置
```
