use std::cell::RefCell;

use wasm_bindgen::JsValue;
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{HtmlAudioElement, SpeechSynthesisUtterance};

/// 音频以静态资源形式随站点发布（`<public>/audio/...`），按题目字段里的相对路径
/// （如 `audio/py_01.mp3`、`audio/prompt/zh_01.mp3`）按需加载，不再编进 Wasm。
fn audio_url(key: &str) -> Option<String> {
    let key = key.trim();
    if key.is_empty() {
        None
    } else {
        Some(key.to_string())
    }
}

/// 提前把音频拉进浏览器缓存，不打断当前播放。
pub fn prefetch(key: Option<&str>) {
    let Some(url) = key.and_then(audio_url) else {
        return;
    };
    if let Some(window) = web_sys::window() {
        let _ = window.fetch_with_str(&url);
    }
}

#[derive(Clone)]
struct PendingAudio {
    audio_key: Option<String>,
    speak_text: Option<String>,
    speak_lang: String,
}

#[derive(Default)]
struct AudioState {
    current: Option<HtmlAudioElement>,
    generation: u64,
    pending: Option<PendingAudio>,
}

thread_local! {
    static STATE: RefCell<AudioState> = RefCell::new(AudioState::default());
}

/// Android WebView（含 Via 等壳浏览器）不提供 `speechSynthesis` / `SpeechSynthesisUtterance`，
/// 访问后调用 `cancel()` / `speak()` 会抛出 JS 异常，打断当前点击事件。这里先做特性检测。
fn speech_synthesis() -> Option<web_sys::SpeechSynthesis> {
    let window = web_sys::window()?;
    let synth = js_sys::Reflect::get(window.as_ref(), &JsValue::from_str("speechSynthesis")).ok()?;
    if synth.is_undefined() || synth.is_null() {
        return None;
    }
    window.speech_synthesis().ok()
}

fn has_speech_utterance() -> bool {
    match js_sys::Reflect::get(&js_sys::global(), &JsValue::from_str("SpeechSynthesisUtterance")) {
        Ok(value) => !value.is_undefined() && !value.is_null(),
        Err(_) => false,
    }
}

fn clear_current(state: &mut AudioState) {
    if let Some(audio) = state.current.take() {
        let _ = audio.pause();
        audio.set_src("");
        let _ = audio.load();
    }
    if let Some(synth) = speech_synthesis() {
        synth.cancel();
    }
}

fn error_name(err: &JsValue) -> String {
    js_sys::Reflect::get(err, &JsValue::from_str("name"))
        .ok()
        .and_then(|name| name.as_string())
        .unwrap_or_default()
}

fn speak_fallback(generation: u64, pending: &PendingAudio) {
    let Some(text) = pending.speak_text.as_deref().filter(|t| !t.trim().is_empty()) else {
        return;
    };
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation != generation {
            return;
        }
        if let Some(synth) = speech_synthesis() {
            synth.cancel();
            if has_speech_utterance() {
                if let Ok(utterance) = SpeechSynthesisUtterance::new_with_text(text) {
                    utterance.set_lang(&pending.speak_lang);
                    utterance.set_rate(0.92);
                    synth.speak(&utterance);
                }
            }
        }
        state.pending = None;
    });
}

/// 播放失败（含同步失败）后的收尾：清掉当前音频，再用浏览器语音兜底。
/// 必须在释放 `STATE` 借用之后调用，否则 `speak_fallback` 会再次 `borrow_mut` 触发 panic。
fn finish_fallback(generation: u64, pending: &PendingAudio) {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        if state.generation != generation {
            return;
        }
        clear_current(&mut state);
    });
    speak_fallback(generation, pending);
}

fn handle_play_failure(generation: u64, pending: PendingAudio, err: Option<JsValue>) {
    let name = err.as_ref().map(error_name).unwrap_or_default();
    if name == "NotAllowedError" {
        // Autoplay was blocked before the first user gesture: keep it pending so the
        // next click retries playback instead of giving up.
        return;
    }
    finish_fallback(generation, &pending);
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum PlaybackStart {
    Playing,
    Fallback,
}

fn start_playback(
    state: &mut AudioState,
    generation: u64,
    pending: &PendingAudio,
) -> PlaybackStart {
    let Some(url) = pending.audio_key.as_deref().and_then(audio_url) else {
        return PlaybackStart::Fallback;
    };
    let audio = match HtmlAudioElement::new_with_src(&url) {
        Ok(audio) => audio,
        Err(_) => return PlaybackStart::Fallback,
    };
    state.current = Some(audio.clone());
    match audio.play() {
        Ok(promise) => {
            let pending = pending.clone();
            spawn_local(async move {
                match JsFuture::from(promise).await {
                    Ok(_) => {
                        STATE.with(|cell| {
                            let mut state = cell.borrow_mut();
                            if state.generation == generation {
                                state.pending = None;
                            }
                        });
                    }
                    Err(err) => handle_play_failure(generation, pending, Some(err)),
                }
            });
            PlaybackStart::Playing
        }
        Err(_) => PlaybackStart::Fallback,
    }
}

/// Play the pre-generated MP3 for a question, falling back to Web Speech API.
pub fn play(audio_key: Option<&str>, speak_text: Option<&str>, speak_lang: &str) {
    let has_audio = audio_key.and_then(audio_url).is_some();
    let has_speech = speak_text.map(|t| !t.trim().is_empty()).unwrap_or(false);
    if !has_audio && !has_speech {
        stop();
        return;
    }

    let pending = PendingAudio {
        audio_key: audio_key.map(str::to_string),
        speak_text: speak_text.map(str::to_string),
        speak_lang: speak_lang.to_string(),
    };

    let mut fallback: Option<(u64, PendingAudio)> = None;
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation += 1;
        let generation = state.generation;
        clear_current(&mut state);
        state.pending = Some(pending.clone());
        if start_playback(&mut state, generation, &pending) == PlaybackStart::Fallback {
            fallback = Some((generation, pending.clone()));
        }
    });
    if let Some((generation, pending)) = fallback {
        finish_fallback(generation, &pending);
    }
}

/// 作答前朗读题干：优先播放预生成的题干 mp3，缺失时回退到浏览器语音朗读中文题干。
pub fn play_prompt(prompt_audio_key: Option<&str>, prompt_text: &str) {
    play(prompt_audio_key, Some(prompt_text), "zh-CN");
}

/// Stop any audio that is currently playing and forget pending playback.
pub fn stop() {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation += 1;
        state.pending = None;
        clear_current(&mut state);
    });
}

/// Retry a blocked autoplay. Safe to call on every user gesture.
pub fn retry_pending() {
    let pending = STATE.with(|cell| cell.borrow().pending.clone());
    let Some(pending) = pending else {
        return;
    };
    let mut fallback: Option<(u64, PendingAudio)> = None;
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        state.generation += 1;
        let generation = state.generation;
        clear_current(&mut state);
        if start_playback(&mut state, generation, &pending) == PlaybackStart::Fallback {
            fallback = Some((generation, pending.clone()));
        }
    });
    if let Some((generation, pending)) = fallback {
        finish_fallback(generation, &pending);
    }
}