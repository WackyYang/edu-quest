# 星芽学堂（edu-quest）— Rust 原生小学四科闯关 App

对标多邻国（Duolingo），覆盖小学**拼音、语文、英语、数学**四科。使用 **Rust + Dioxus (WebAssembly)** 原生开发，前期聚焦网页端，核心题库与闯关引擎完全平台无关，后续可直接扩展到 iOS / Android。

## 目录结构

```text
edu_quest/
├── Cargo.toml                  # Cargo Workspace 配置
├── crates/
│   ├── core/                   # 平台无关核心库（零 UI/Web 依赖）
│   │   └── src/
│   │       ├── schema.rs       # 四科统一题型 Schema + 拼音声调合成
│   │       ├── engine.rs       # 微关卡引擎（错题重排、连胜、XP、防通关循环）
│   │       └── lib.rs          # JSON 加载与单元测试
│   ├── content-cli/            # 题库校验工具（检查重 ID、答案越界、缺失发音提示）
│   └── web/                    # Dioxus 0.6 前端（Wasm）
│       ├── Dioxus.toml
│       └── src/main.rs
├── assets/
│   ├── curriculum/g1_s1.json   # 一年级上册 8 个微关卡 × 6 题 = 48 题
│   └── audio/                  # 预生成的标准发音 MP3 存放目录
└── scripts/
    └── generate_audio.py       # 批量预生成标准发音脚本（edge-tts）
```

## 快速开始（本地运行）

### 1. 跑核心引擎单元测试 & 题库校验

```bash
cargo test -p edu-quest-core
cargo run -p edu-quest-content-cli
```

### 2. 启动网页端（Dioxus）

先安装 `wasm32-unknown-unknown` 目标和 Dioxus CLI：

```bash
rustup target add wasm32-unknown-unknown
cargo install dioxus-cli
cd crates/web
dx serve
```

### 3. 构建静态网页部署包

```bash
cd crates/web
dx bundle --release
```

产物为纯静态 HTML/JS/Wasm，可直接托管到 GitHub Pages 或 Cloudflare Pages。

## 批量生成标准发音音频（推荐）

浏览器自带的 TTS 在不同系统上音色和声调差异较大。运行以下脚本可将 48 道题的 `speak_text` 预生成为清晰的 MP3 音频并回写 `audio_key`：

```bash
pip install edge-tts
python3 scripts/generate_audio.py
```

## 后续扩展开源教材知识图谱

参考 GitHub 上的结构化开源数据集（避免直接分发教材 PDF 原书内容）：
- `mmlong818/k12-knowledge-points`（K12 知识点与前置关系）
- `xiaoyang111222/cn-math-taxonomy`（JSON 学科知识图谱）
- `NBrangerF/China-Textbook-New`（仅用于核对最新单元顺序与课标版本）
