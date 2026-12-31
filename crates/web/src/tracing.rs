use dioxus::prelude::*;
use edu_quest_core::{Question, Subject};

/// 从语文/拼音题目里挑一个适合描红的汉字：优先题干引号里的字，其次发音文本里的第一个汉字。
pub fn target_char(subject: Subject, question: &Question) -> Option<String> {
    if !matches!(subject, Subject::Chinese | Subject::Pinyin) {
        return None;
    }
    if let Some(ch) = question.trace_char.as_deref() {
        if let Some(c) = ch.chars().find(|c| ('\u{4e00}'..='\u{9fff}').contains(c)) {
            return Some(c.to_string());
        }
    }
    let is_cjk = |c: char| ('\u{4e00}'..='\u{9fff}').contains(&c);

    let quoted = |text: &str| -> Option<char> {
        let mut chars = text.chars();
        while let Some(c) = chars.next() {
            if matches!(c, '“' | '「' | '‘') {
                for inner in chars.by_ref() {
                    if matches!(inner, '”' | '」' | '’') {
                        break;
                    }
                    if is_cjk(inner) {
                        return Some(inner);
                    }
                }
            }
        }
        None
    };

    if let Some(c) = quoted(question.payload.prompt()) {
        return Some(c.to_string());
    }
    if let Some(text) = question.speak_text.as_deref() {
        if let Some(c) = text.chars().find(|c| is_cjk(*c)) {
            return Some(c.to_string());
        }
    }
    question
        .payload
        .prompt()
        .chars()
        .find(|c| is_cjk(*c))
        .map(|c| c.to_string())
}

fn sanitize_key(raw: &str) -> String {
    raw.chars()
        .map(|c| if c.is_ascii_alphanumeric() || c == '_' { c } else { '_' })
        .collect()
}

#[derive(Debug, Clone, PartialEq)]
struct TracingFeedback {
    title: String,
    detail: String,
    good: bool,
}

fn build_script(key: &str, character: &str) -> String {
    let template = r##"
(function () {
  const KEY = "__KEY__";
  const CHAR = "__CHAR__";
  const SIZE = 220;
  const canvas = document.getElementById("hz-canvas-" + KEY);
  const stage = document.getElementById("hz-stage-" + KEY);
  if (!canvas || !stage) return;

  const registry = (window.__eduqTracing = window.__eduqTracing || {});
  if (registry[KEY] && registry[KEY].abort) {
    try { registry[KEY].abort.abort(); } catch (_) {}
  }
  const abort = new AbortController();
  registry[KEY] = { abort: abort, writer: null, clear: null, finish: null };
  stage.innerHTML = "";

  const dpr = window.devicePixelRatio || 1;
  canvas.width = Math.round(SIZE * dpr);
  canvas.height = Math.round(SIZE * dpr);
  const ctx = canvas.getContext("2d");
  ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
  ctx.lineCap = "round";
  ctx.lineJoin = "round";
  ctx.lineWidth = 10;
  ctx.strokeStyle = "#1cb0f6";
  ctx.fillStyle = "#1cb0f6";

  const st = { mode: "canvas", drawing: false, strokes: 0, writer: null };
  let last = null;

  const pos = (e) => {
    const r = canvas.getBoundingClientRect();
    return { x: (e.clientX - r.left) * SIZE / r.width, y: (e.clientY - r.top) * SIZE / r.height };
  };
  const onDown = (e) => {
    if (e.pointerType === "mouse" && e.button !== 0) return;
    e.preventDefault();
    st.drawing = true;
    st.strokes += 1;
    last = pos(e);
    if (canvas.setPointerCapture && e.pointerId !== undefined) {
      try { canvas.setPointerCapture(e.pointerId); } catch (_) {}
    }
    ctx.beginPath();
    ctx.arc(last.x, last.y, 5, 0, Math.PI * 2);
    ctx.fill();
    try { dioxus.send({ type: "draw" }); } catch (_) {}
  };
  const onMove = (e) => {
    if (!st.drawing || !last) return;
    e.preventDefault();
    const p = pos(e);
    ctx.beginPath();
    ctx.moveTo(last.x, last.y);
    ctx.lineTo(p.x, p.y);
    ctx.stroke();
    last = p;
  };
  const onUp = () => { st.drawing = false; last = null; };
  canvas.addEventListener("pointerdown", onDown, { signal: abort.signal });
  canvas.addEventListener("pointermove", onMove, { signal: abort.signal });
  window.addEventListener("pointerup", onUp, { signal: abort.signal });
  window.addEventListener("pointercancel", onUp, { signal: abort.signal });

  const clearCanvas = () => {
    ctx.save();
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.clearRect(0, 0, canvas.width, canvas.height);
    ctx.restore();
    st.strokes = 0;
  };

  const scoreCanvas = () => {
    if (st.strokes === 0) return { score: 0, empty: true };
    const guide = document.createElement("canvas");
    guide.width = SIZE;
    guide.height = SIZE;
    const gctx = guide.getContext("2d");
    gctx.font = "200px KaiTi, STKaiti, 'Kaiti SC', 'Noto Serif SC', serif";
    gctx.textAlign = "center";
    gctx.textBaseline = "middle";
    gctx.fillStyle = "#000";
    gctx.fillText(CHAR, SIZE / 2, SIZE / 2 + 6);
    const gdata = gctx.getImageData(0, 0, SIZE, SIZE).data;

    const ink = document.createElement("canvas");
    ink.width = SIZE;
    ink.height = SIZE;
    const ictx = ink.getContext("2d");
    ictx.drawImage(canvas, 0, 0, SIZE, SIZE);
    const idata = ictx.getImageData(0, 0, SIZE, SIZE).data;

    const inkAt = (x, y) => (x < 0 || y < 0 || x >= SIZE || y >= SIZE) ? false : idata[(y * SIZE + x) * 4 + 3] > 40;
    const guideAt = (x, y) => (x < 0 || y < 0 || x >= SIZE || y >= SIZE) ? false : gdata[(y * SIZE + x) * 4 + 3] > 40;
    const near = (fn, x, y, r) => {
      for (let dy = -r; dy <= r; dy += 2) {
        for (let dx = -r; dx <= r; dx += 2) {
          if (fn(x + dx, y + dy)) return true;
        }
      }
      return false;
    };

    let guideCount = 0, hit = 0, inkCount = 0, inside = 0;
    for (let y = 0; y < SIZE; y += 2) {
      for (let x = 0; x < SIZE; x += 2) {
        if (gdata[(y * SIZE + x) * 4 + 3] > 40) {
          guideCount += 1;
          if (near(inkAt, x, y, 10)) hit += 1;
        }
        if (idata[(y * SIZE + x) * 4 + 3] > 40) {
          inkCount += 1;
          if (near(guideAt, x, y, 10)) inside += 1;
        }
      }
    }
    const recall = guideCount > 0 ? hit / guideCount : 0;
    const precision = inkCount > 0 ? inside / inkCount : 0;
    const denom = recall + precision;
    const f1 = denom > 0 ? (2 * recall * precision) / denom : 0;
    const score = Math.max(0, Math.min(100, Math.round(f1 * 125)));
    return { score: score, empty: false };
  };

  const startQuiz = (writer) => {
    writer.quiz({
      showHintAfterMisses: 2,
      highlightOnComplete: true,
      onCorrectStroke: () => { try { dioxus.send({ type: "draw" }); } catch (_) {} },
      onComplete: (summary) => {
        const mistakes = (summary && summary.totalMistakes) || 0;
        try {
          dioxus.send({
            type: "finished",
            mode: "hw",
            mistakes: mistakes,
            score: Math.max(20, 100 - mistakes * 12),
          });
        } catch (_) {}
      },
    });
  };

  const tryHanziWriter = () => {
    if (!window.HanziWriter) return;
    let settled = false;
    const timer = setTimeout(() => {
      if (settled) return;
      settled = true;
      try { dioxus.send({ type: "mode", mode: "canvas" }); } catch (_) {}
    }, 5000);
    try {
      const writer = window.HanziWriter.create(stage, CHAR, {
        width: SIZE,
        height: SIZE,
        padding: 10,
        showOutline: true,
        showCharacter: false,
        strokeColor: "#1cb0f6",
        outlineColor: "#cbd5e1",
        drawingColor: "#1cb0f6",
        drawingWidth: 14,
        outlineWidth: 2,
        charDataLoader: (char, onComplete, onError) => {
          fetch("https://cdn.jsdelivr.net/npm/hanzi-writer-data@2.0.1/" + encodeURIComponent(char) + ".json")
            .then((r) => { if (!r.ok) throw new Error("status " + r.status); return r.json(); })
            .then(onComplete)
            .catch(onError);
        },
        onLoadCharDataSuccess: () => {
          if (settled) return;
          settled = true;
          clearTimeout(timer);
          st.mode = "hw";
          st.writer = writer;
          registry[KEY].writer = writer;
          startQuiz(writer);
          try { dioxus.send({ type: "mode", mode: "hw" }); } catch (_) {}
        },
        onLoadCharDataError: () => {
          if (settled) return;
          settled = true;
          clearTimeout(timer);
          try { dioxus.send({ type: "mode", mode: "canvas" }); } catch (_) {}
        },
      });
    } catch (_) {
      if (!settled) {
        settled = true;
        clearTimeout(timer);
        try { dioxus.send({ type: "mode", mode: "canvas" }); } catch (_) {}
      }
    }
  };
  const clearAll = () => {
    clearCanvas();
    if (st.writer) {
      try { st.writer.cancelQuiz(); startQuiz(st.writer); } catch (_) {}
    }
  };
  const finishTrace = () => {
    if (st.mode === "hw") return { type: "hint" };
    const res = scoreCanvas();
    return { type: "finished", mode: "canvas", score: res.score, empty: res.empty };
  };
  registry[KEY].clear = clearAll;
  registry[KEY].finish = finishTrace;

  tryHanziWriter();
})();
"##;
    template
        .replace("__KEY__", key)
        .replace("__CHAR__", character)
}

/// 汉字描红面板：优先用 hanzi-writer 做笔顺引导；CDN/字库加载失败时自动降级为纯 Canvas 底字描红。
#[component]
pub fn TracingPanel(
    character: String,
    dom_key: String,
    #[props(default)] on_score: EventHandler<u32>,
) -> Element {
    let mut mode = use_signal(|| "canvas".to_string());
    let mut feedback = use_signal(|| Option::<TracingFeedback>::None);

    let key = sanitize_key(&dom_key);
    let canvas_id = format!("hz-canvas-{key}");
    let stage_id = format!("hz-stage-{key}");

    let handle_msg = move |msg: serde_json::Value| {
        let kind = msg.get("type").and_then(|v| v.as_str()).unwrap_or("");
        match kind {
            "mode" => {
                if let Some(m) = msg.get("mode").and_then(|v| v.as_str()) {
                    mode.set(m.to_string());
                }
            }
            "draw" => {
                if feedback.read().is_some() {
                    feedback.set(None);
                }
            }
            "hint" => {
                feedback.set(Some(TracingFeedback {
                    title: "按笔顺把字写完吧".to_string(),
                    detail: "跟着描红格里的笔顺提示，一笔一笔写，写完会自动评分～".to_string(),
                    good: true,
                }));
            }
            "finished" => {
                let score = msg.get("score").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                let empty = msg
                    .get("empty")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                let is_hw = msg.get("mode").and_then(|v| v.as_str()) == Some("hw");
                let mistakes = msg.get("mistakes").and_then(|v| v.as_u64()).unwrap_or(0);
                if !empty {
                    on_score.call(score);
                }
                feedback.set(Some(if empty {
                    TracingFeedback {
                        title: "先在米字格里写一写吧".to_string(),
                        detail: "按住鼠标或手指，照着底字描一遍。".to_string(),
                        good: false,
                    }
                } else if is_hw {
                    TracingFeedback {
                        title: "写好了！笔顺全部正确 🎉".to_string(),
                        detail: if mistakes == 0 {
                            format!("得分 {score} 分，一笔都没写错，太厉害了！")
                        } else {
                            format!("得分 {score} 分，中间写错了 {mistakes} 笔，再描一遍会更熟练哦～")
                        },
                        good: true,
                    }
                } else {
                    TracingFeedback {
                        title: "写好了！".to_string(),
                        detail: format!("描红得分 {score} 分，可以点“重写”再描一遍。"),
                        good: score >= 60,
                    }
                }));
            }
            _ => {}
        }
    };

    let effect_char = character.clone();
    let effect_key = key.clone();
    use_effect(move || {
        let ch = effect_char.clone();
        let k = effect_key.clone();
        mode.set("canvas".to_string());
        feedback.set(None);
        let script = build_script(&k, &ch);
        let mut ev = dioxus::document::eval(&script);
        spawn(async move {
            let mut hm = handle_msg;
            while let Ok(msg) = ev.recv::<serde_json::Value>().await {
                hm(msg);
            }
        });
    });

    let is_hw = mode.read().as_str() == "hw";
    let fb = feedback.read().clone();

    let clear_key = key.clone();
    let mut clear = move |_| {
        let script = format!(
            "return (window.__eduqTracing && window.__eduqTracing['{clear_key}'] && window.__eduqTracing['{clear_key}'].clear()) || true;"
        );
        let _ = dioxus::document::eval(&script);
        feedback.set(None);
    };
    let finish_key = key.clone();
    let finish = move |_| {
        let script = format!(
            "return (window.__eduqTracing && window.__eduqTracing['{finish_key}'] && window.__eduqTracing['{finish_key}'].finish()) || null;"
        );
        let mut hm = handle_msg;
        spawn(async move {
            if let Ok(msg) = dioxus::document::eval(&script).join::<serde_json::Value>().await {
                hm(msg);
            }
        });
    };

    rsx! {
        div { class: "bg-white rounded-3xl border-2 border-amber-200 p-5 space-y-4",
            div { class: "flex flex-wrap items-center justify-between gap-2",
                div {
                    div { class: "text-xs font-extrabold text-amber-500", "✍️ 汉字描红 · 笔顺练习" }
                    div { class: "text-lg font-extrabold text-slate-800 mt-0.5", "描一描 “{character}”" }
                }
                span { class: "text-xs font-bold text-slate-400",
                    if is_hw { "笔顺模式（hanzi-writer）" } else { "描红模式（Canvas）" }
                }
            }

            div { class: "flex flex-col sm:flex-row items-center gap-4",
                div { class: "relative w-[220px] h-[220px] rounded-2xl border-2 border-amber-300 bg-amber-50 overflow-hidden shrink-0",
                    // 田字格辅助线
                    div { class: "absolute inset-y-0 left-1/2 w-px border-l border-dashed border-amber-300 pointer-events-none" }
                    div { class: "absolute inset-x-0 top-1/2 h-px border-t border-dashed border-amber-300 pointer-events-none" }
                    // 降级方案：半透明底字 + Canvas 手写
                    if !is_hw {
                        div { class: "absolute inset-0 flex items-center justify-center pointer-events-none select-none text-slate-300",
                            style: "font-family: KaiTi, STKaiti, 'Kaiti SC', 'Noto Serif SC', serif; font-size: 190px; line-height: 1;",
                            "{character}"
                        }
                    }
                    canvas {
                        id: "{canvas_id}",
                        class: if is_hw { "hidden" } else { "absolute inset-0 w-full h-full cursor-crosshair touch-none" },
                        style: "touch-action: none;",
                    }
                    // hanzi-writer 挂载点（加载成功后显示）
                    div {
                        id: "{stage_id}",
                        class: if is_hw { "relative w-[220px] h-[220px] flex items-center justify-center" } else { "hidden" },
                    }
                }

                div { class: "flex-1 space-y-3 w-full",
                    if let Some(f) = fb {
                        div {
                            class: if f.good { "p-3 rounded-2xl bg-[#d7ffb8] border-2 border-[#58cc02]" } else { "p-3 rounded-2xl bg-amber-50 border-2 border-amber-300" },
                            div { class: "font-extrabold text-slate-800 text-sm", "{f.title}" }
                            div { class: "text-xs text-slate-600 mt-1", "{f.detail}" }
                        }
                    } else {
                        div { class: "text-sm text-slate-500",
                            if is_hw {
                                "跟着笔顺动画的提示，在格子里按正确笔顺写出 “{character}”。"
                            } else {
                                "照着半透明底字，“{character}” 在米字格里描一遍，支持鼠标和触摸。"
                            }
                        }
                    }
                    div { class: "flex flex-wrap items-center gap-2",
                        button {
                            class: "px-4 py-2.5 rounded-2xl bg-slate-100 hover:bg-slate-200 text-slate-700 font-extrabold text-sm",
                            onclick: move |e| clear(e),
                            "🔄 清空重写"
                        }
                        if !is_hw {
                            button {
                                class: "px-5 py-2.5 rounded-2xl bg-[#58cc02] text-white font-extrabold text-sm border-b-4 border-[#46a302]",
                                onclick: move |e| finish(e),
                                "✍️ 我写好了"
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use edu_quest_core::load_lessons_from_json;

    const RAW: &str = include_str!("../../../assets/curriculum/g1_s1.json");

    #[test]
    fn picks_a_character_for_chinese_and_pinyin_questions() {
        let lessons = load_lessons_from_json(RAW).unwrap();
        let find = |id: &str| {
            lessons
                .iter()
                .find_map(|l| l.questions.iter().find(|q| q.id == id).map(|q| (l.subject, q)))
                .unwrap()
        };

        let (subj, q) = find("zh_01");
        assert_eq!(target_char(subj, q).as_deref(), Some("太"));
        let (subj, q) = find("zh_02");
        assert_eq!(target_char(subj, q).as_deref(), Some("白"));
        let (subj, q) = find("py_01");
        assert_eq!(target_char(subj, q).as_deref(), Some("八"));
    }

    #[test]
    fn skips_non_chinese_subjects() {
        let lessons = load_lessons_from_json(RAW).unwrap();
        let (subj, q) = lessons
            .iter()
            .flat_map(|l| l.questions.iter().map(move |q| (l.subject, q)))
            .find(|(_, q)| q.id == "en_01")
            .unwrap();
        assert!(target_char(subj, q).is_none());
        let (subj, q) = lessons
            .iter()
            .flat_map(|l| l.questions.iter().map(move |q| (l.subject, q)))
            .find(|(_, q)| q.id == "ma_01")
            .unwrap();
        assert!(target_char(subj, q).is_none());
    }

    #[test]
    fn script_embeds_key_and_character() {
        let script = build_script("q_zh_01", "日");
        assert!(script.contains("const KEY = \"q_zh_01\";"));
        assert!(script.contains("const CHAR = \"日\";"));
        assert!(!script.contains("__KEY__"));
    }
}
