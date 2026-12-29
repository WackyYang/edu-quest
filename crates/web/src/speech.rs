use serde::Deserialize;

#[derive(Debug, Deserialize)]
struct RecognitionReply {
    ok: bool,
    #[serde(default)]
    text: Option<String>,
    #[serde(default)]
    error: Option<String>,
}

/// 调用浏览器 Web Speech Recognition 识别一次朗读，返回识别到的文本。
pub async fn recognize(lang: &str) -> Result<String, String> {
    let lang_json = serde_json::to_string(lang).unwrap_or_else(|_| "\"zh-CN\"".to_string());
    let script = format!(
        r#"
(function() {{
  const SR = window.SpeechRecognition || window.webkitSpeechRecognition;
  if (!SR) {{ dioxus.send(JSON.stringify({{ ok: false, error: "unsupported" }})); return; }}
  if (window.__eqRec) {{ try {{ window.__eqRec.abort(); }} catch (e) {{}} }}
  const rec = new SR();
  window.__eqRec = rec;
  rec.lang = {lang};
  rec.interimResults = false;
  rec.maxAlternatives = 1;
  let done = false;
  const finish = (payload) => {{
    if (done) return;
    done = true;
    dioxus.send(JSON.stringify(payload));
  }};
  const timer = setTimeout(() => finish({{ ok: false, error: "timeout" }}), 12000);
  rec.onresult = (e) => {{
    clearTimeout(timer);
    let text = "";
    try {{ text = e.results[0][0].transcript || ""; }} catch (err) {{}}
    finish({{ ok: true, text: text }});
  }};
  rec.onerror = (e) => {{ clearTimeout(timer); finish({{ ok: false, error: (e && e.error) || "error" }}); }};
  rec.onend = () => {{ clearTimeout(timer); finish({{ ok: false, error: "no-speech" }}); }};
  try {{ rec.start(); }} catch (e) {{ clearTimeout(timer); finish({{ ok: false, error: "start-failed" }}); }}
}})();
"#,
        lang = lang_json
    );
    let mut eval = dioxus::document::eval(&script);
    let raw = eval
        .recv::<String>()
        .await
        .map_err(|_| "语音识别没有响应，请再试一次".to_string())?;
    let reply: RecognitionReply =
        serde_json::from_str(&raw).map_err(|_| "语音识别结果解析失败".to_string())?;
    if reply.ok {
        Ok(reply.text.unwrap_or_default().trim().to_string())
    } else {
        Err(friendly_error(reply.error.as_deref().unwrap_or_default()))
    }
}

fn friendly_error(code: &str) -> String {
    match code {
        "unsupported" => "当前浏览器不支持语音识别，可以点“我读完了”继续".to_string(),
        "not-allowed" | "service-not-allowed" => {
            "没有麦克风权限，请在浏览器里允许使用麦克风".to_string()
        }
        "no-speech" => "没有听到声音，靠近一点再试一次吧".to_string(),
        "audio-capture" => "没有找到麦克风，请检查设备".to_string(),
        "network" => "语音识别服务暂时不可用，可以点“我读完了”继续".to_string(),
        "aborted" => "语音识别被取消了，再试一次吧".to_string(),
        "timeout" => "等了一会儿没听到，再试一次吧".to_string(),
        _ => "语音识别失败，再试一次吧".to_string(),
    }
}

/// 浏览器完全不支持识别或服务不可用时，允许降级为自评模式。
pub fn allows_fallback(err: &str) -> bool {
    err.contains("不支持") || err.contains("暂时不可用")
}
