use edu_quest_core::{load_lessons_from_json, Lesson};
use futures_util::future::join_all;
use gloo_net::http::Request;

/// 题库 JSON 的静态资源清单（构建时从 assets/curriculum 复制到 public/curriculum）。
/// 顺序与历史上的内置顺序一致：12 册教材 → 英语学习路径 → 数学路径 → 拼音 S5 → 语文短文阅读。
pub const CURRICULUM_FILES: &[&str] = &[
    "g1_s1.json",
    "g1_s2.json",
    "g2_s1.json",
    "g2_s2.json",
    "g3_s1.json",
    "g3_s2.json",
    "g4_s1.json",
    "g4_s2.json",
    "g5_s1.json",
    "g5_s2.json",
    "g6_s1.json",
    "g6_s2.json",
    "english_path.json",
    "english_path_p3.json",
    "english_path_story.json",
    "english_path_talk.json",
    "english_path_read.json",
    "math_path.json",
    "pinyin_s5.json",
    "chinese_reading.json",
];

async fn fetch_file(name: &str) -> Result<String, String> {
    let url = format!("curriculum/{name}");
    let resp = Request::get(&url)
        .send()
        .await
        .map_err(|err| format!("题库 {name} 加载失败：{err}"))?;
    if !resp.ok() {
        return Err(format!("题库 {name} 加载失败：HTTP {}", resp.status()));
    }
    resp.text()
        .await
        .map_err(|err| format!("题库 {name} 读取失败：{err}"))
}

/// 按需从静态资源并发加载全部题库 JSON，解析为四科关卡。
pub async fn load_all_lessons() -> Result<Vec<Lesson>, String> {
    let bodies = join_all(CURRICULUM_FILES.iter().map(|name| fetch_file(name))).await;
    let mut lessons = Vec::new();
    for (name, body) in CURRICULUM_FILES.iter().zip(bodies) {
        let text = body?;
        let parsed =
            load_lessons_from_json(&text).map_err(|err| format!("题库 {name} 解析失败：{err}"))?;
        lessons.extend(parsed);
    }
    Ok(lessons)
}
