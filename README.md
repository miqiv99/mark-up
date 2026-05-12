# MarkUp

[English](#english) | [中文](#中文)

---

## English

A lightweight desktop app that converts Markdown files to HTML and PDF, built with Tauri v2.

### Features

- Drag & drop or select `.md` files
- GitHub-style HTML live preview
- Export to HTML file
- Export to PDF via headless Chromium rendering
- A4 / Letter / A3 page formats with adjustable margins

### Tech Stack

- **Framework**: Tauri v2 (Rust + WebView)
- **Markdown Parser**: pulldown-cmark (GFM support)
- **PDF Renderer**: chromiumoxide (Chrome DevTools Protocol)

### Prerequisites

- [Rust](https://rustup.rs/) (rustc + cargo)
- [Node.js](https://nodejs.org/) (npm)
- Windows WebView2 (pre-installed on Windows 11)

### Getting Started

```bash
# Install dependencies
npm install

# Run in dev mode
npx tauri dev

# Build installer (.msi)
npx tauri build
```

Build output: `src-tauri/target/release/bundle/`

### Project Structure

```
├── src/                    # Frontend
│   ├── index.html          # Main page
│   ├── style.css           # UI styles
│   └── main.js             # App logic
└── src-tauri/              # Rust backend
    ├── src/
    │   ├── main.rs         # Entry point
    │   ├── lib.rs          # Tauri commands
    │   └── markdown.rs     # MD → HTML conversion
    ├── capabilities/       # Plugin permissions
    └── tauri.conf.json     # Tauri config
```

---

## 中文

基于 Tauri v2 构建的轻量级 Markdown 转 PDF 桌面应用。

### 功能

- 拖拽或选择 `.md` 文件
- GitHub 风格 HTML 实时预览
- 导出为 HTML 文件
- 通过 Chromium 无头浏览器渲染并导出为 PDF
- 支持 A4 / Letter / A3 页面格式，可自定义边距

### 技术栈

- **框架**: Tauri v2 (Rust + WebView)
- **Markdown 解析**: pulldown-cmark（支持 GFM）
- **PDF 渲染**: chromiumoxide（Chrome DevTools Protocol）

### 前置条件

- [Rust](https://rustup.rs/) (rustc + cargo)
- [Node.js](https://nodejs.org/) (npm)
- Windows WebView2（Win11 自带）

### 快速开始

```bash
# 安装依赖
npm install

# 启动开发模式
npx tauri dev

# 构建安装包 (.msi)
npx tauri build
```

构建产物位于 `src-tauri/target/release/bundle/`

### 项目结构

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
