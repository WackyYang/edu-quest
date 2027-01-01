# 蓁宝学堂（edu-quest）— Rust 原生小学四科闯关 App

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
│   ├── content-cli/            # 题库校验工具（单文件 / 批量查重查漏 + 骨架覆盖率报告）
│   └── web/                    # Dioxus 0.6 前端（Wasm）
│       ├── Dioxus.toml
│       └── src/main.rs
├── assets/
│   ├── curriculum/             # 一至六年级上/下册 g1_s1 … g6_s2（12 册，每册 8 关 × 10 题 = 80 题，共 960 题）
│   │   ├── kg_skeleton.json    # 一、二年级四科课程骨架（由 import_k12_kg.py 生成）
│   │   └── outline_g1_g2.json  # 人工整理的一、二年级单元大纲（含知识点匹配关键词）
│   └── audio/                  # 预生成的标准发音 MP3 存放目录
└── scripts/
    ├── import_k12_kg.py        # 开源 K12 知识点 → 课程骨架 + 单元知识点匹配
    └── generate_audio.py       # 批量预生成标准发音脚本（edge-tts）
```

## 快速开始（本地运行）

### 1. 跑核心引擎单元测试 & 题库校验

```bash
cargo test -p edu-quest-core
cargo test -p edu-quest-content-cli
cargo run -p edu-quest-content-cli -- --all assets/curriculum
```

批量校验会递归检查所有题库：跨文件重复的关卡 ID / 题目 ID / audio_key、缺失字段（phonetic / speak_text / speak_lang / audio_key）、答案越界、选项重复、node_id 不一致，并对照 `assets/curriculum/kg_skeleton.json` 输出各年级学期的覆盖率与漏项。`audio_key` 对应的 MP3 暂缺时只告警不失败。

重新生成课程骨架（需要先拉取开源知识点仓库）：

```bash
git clone --depth 1 https://github.com/mmlong818/k12-knowledge-points.git /tmp/k12
python3 scripts/import_k12_kg.py \
  --input /tmp/k12/split/小学 \
  --outline assets/curriculum/outline_g1_g2.json \
  --output assets/curriculum/kg_skeleton.json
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

### 4. 手机 PWA（添加到主屏幕 / 离线打开）

`crates/web/pwa/` 存放 `manifest.webmanifest`、`service-worker.js` 和图标（图标由 `scripts/generate_pwa_icons.py` 生成）。`.github/workflows/pages.yml` 在打包后把 PWA 文件复制进站点目录，并由 `scripts/prepare_pwa.py` 注入 `<link rel="manifest">`、`theme-color`、`apple-touch-icon` 和 Service Worker 注册脚本，同时生成 `precache-manifest.json` 供 Service Worker 预缓存应用壳（wasm / js / 图标 / CDN 脚本）。

- 应用壳（HTML / wasm / js）走缓存优先，断网仍能打开并进入地图；
- 音频和汉字字表按需下载并缓存，断网时已听过的题仍可播放；
- 手机浏览器菜单里选「添加到主屏幕」，从桌面图标打开即为全屏 App 体验（带 safe-area 适配）。

## 批量生成标准发音音频（推荐）

浏览器自带的 TTS 在不同系统上音色和声调差异较大。运行以下脚本可将题库的 `speak_text` 与题干预生成为清晰的 MP3 音频并回写 `audio_key` / `prompt_audio_key`：

```bash
pip install edge-tts
python3 scripts/generate_audio.py
```

网页端不会把 MP3 编进 Wasm：`dx bundle` 之后由 `.github/workflows/pages.yml` 把 `assets/audio/` 复制到站点静态目录 `audio/`，前端按题目里的 `audio_key` / `prompt_audio_key`（如 `audio/py_01.mp3`、`audio/prompt/zh_01.mp3`）用相对路径按需加载（因此在 GitHub Pages 的 `/edu-quest/` 子路径下也能直接播放），并提前预取下一题的音频。题目出现时自动播放，点击「🔊 听发音」可随时重播；音频缺失或播放失败时自动回退到浏览器 `speechSynthesis`。数学题则根据 `hint_visual`（emoji、分组数量、运算符或规律序列）渲染实物图示。

## 后续扩展开源教材知识图谱

## 开源教材知识图谱与课程骨架

课程骨架 `assets/curriculum/kg_skeleton.json` 来自 GitHub 开源数据集，避免直接分发教材 PDF 原书内容：
- `mmlong818/k12-knowledge-points`（K12 知识点与前置关系，许可证 PolyForm Noncommercial 1.0.0，仅限非商业使用）
- `xiaoyang111222/cn-math-taxonomy`（JSON 学科知识图谱，用于核对数学单元顺序）
- `NBrangerF/China-Textbook-New`（仅用于核对最新单元顺序与课标版本）

当前骨架覆盖一、二年级四个学期、四科共 32 个单元；三年级至六年级上、下册题库（`g3_s1.json` … `g6_s2.json`，共 8 册 64 关 640 题）按人教版课标人工整理，未纳入骨架文件。首页「🎒 选择课本」可在 12 册之间切换，每册进度独立保存。`scripts/import_k12_kg.py` 从 `mmlong818/k12-knowledge-points` 的 `split/小学` 中按年级学期和关键词为语文/数学单元挂载真实知识点；该数据集的小学英语从三年级开始、且不含拼音学科，因此一、二年级英语与拼音单元在 `outline_g1_g2.json` 中标记为 `curated`，按人教版单元顺序人工整理。
