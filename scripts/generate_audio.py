#!/usr/bin/env python3
"""
批量从题库 JSON 生成标准发音 MP3 音频（答案/示范音频 + 题干朗读音频）。
用法（本地安装依赖后运行）：
    pip install edge-tts
    python3 scripts/generate_audio.py                      # 默认处理 assets/curriculum/g*.json
    python3 scripts/generate_audio.py path/to/bank.json    # 只处理指定题库
"""
import asyncio
import glob
import json
import os
import sys

DEFAULT_PATTERN = "assets/curriculum/g*.json"
OUT_DIR = "assets/audio"
PROMPT_DIR = "assets/audio/prompt"
MAX_CONCURRENCY = 2

VOICE_MAP = {
    "zh-CN": "zh-CN-XiaoxiaoNeural",  # 亲切清晰的中文女声
    "en-US": "en-US-AriaNeural",      # 自然的英文美音
}


def prompt_voice(prompt_text):
    """题干含中文或纯数字算式（数学题）用中文声音，纯英文题干（绘本理解题等）用英文声音。"""
    if any('\u4e00' <= ch <= '\u9fff' for ch in prompt_text):
        return VOICE_MAP["zh-CN"]
    if any(ch.isalpha() for ch in prompt_text):
        return VOICE_MAP["en-US"]
    return VOICE_MAP["zh-CN"]


def resolve_banks(argv):
    if argv:
        return argv
    return sorted(glob.glob(DEFAULT_PATTERN))


async def synthesize(edge_tts, text, voice, out_path):
    for attempt in range(5):
        try:
            communicate = edge_tts.Communicate(text, voice, rate="-8%")
            await communicate.save(out_path)
            return True
        except Exception as e:
            print(f"  Attempt {attempt+1} failed: {e}. Retrying in {attempt+1}s...", flush=True)
            await asyncio.sleep(attempt + 1)
    return False


async def generate_bank(edge_tts, curriculum):
    os.makedirs(OUT_DIR, exist_ok=True)
    os.makedirs(PROMPT_DIR, exist_ok=True)
    with open(curriculum, encoding="utf-8") as f:
        lessons = json.load(f)

    jobs = []
    for lesson in lessons:
        for q in lesson["questions"]:
            text = q.get("speak_text")
            if not text:
                continue
            lang = q.get("speak_lang", "zh-CN")
            voice = VOICE_MAP.get(lang, "zh-CN-XiaoxiaoNeural")
            out_path = os.path.join(OUT_DIR, f"{q['id']}.mp3")
            q["audio_key"] = f"audio/{q['id']}.mp3"
            jobs.append((text, voice, out_path, curriculum))

            payload = q.get("payload") or {}
            if payload.get("kind") == "story_read":
                pages = payload.get("pages") or []
                story_parts = []
                for idx, page in enumerate(pages, start=1):
                    text = (page.get("text") or "").strip()
                    if not text:
                        continue
                    story_parts.append(text)
                    page["audio_key"] = f"audio/{q['id']}_p{idx}.mp3"
                    jobs.append((text, VOICE_MAP["en-US"],
                                 os.path.join(OUT_DIR, f"{q['id']}_p{idx}.mp3"), curriculum))
                if story_parts:
                    payload["audio_key"] = f"audio/{q['id']}_all.mp3"
                    jobs.append((" ".join(story_parts), VOICE_MAP["en-US"],
                                 os.path.join(OUT_DIR, f"{q['id']}_all.mp3"), curriculum))

            if payload.get("kind") == "pinyin_reading":
                for pi, passage in enumerate(payload.get("passages") or [], start=1):
                    lines = passage.get("lines") or []
                    passage_parts = []
                    for li, line in enumerate(lines, start=1):
                        line_text = (line.get("hanzi") or "").strip()
                        if not line_text:
                            continue
                        passage_parts.append(line_text)
                        key = line.get("audio_key") or f"audio/{q['id']}_p{pi}_{li}.mp3"
                        line["audio_key"] = key
                        rel = key[len("audio/"):] if key.startswith("audio/") else key
                        jobs.append((line_text, voice, os.path.join(OUT_DIR, rel), curriculum))
                    if passage_parts:
                        key = passage.get("audio_key") or f"audio/{q['id']}_p{pi}.mp3"
                        passage["audio_key"] = key
                        rel = key[len("audio/"):] if key.startswith("audio/") else key
                        jobs.append(("".join(passage_parts), voice,
                                     os.path.join(OUT_DIR, rel), curriculum))

            if payload.get("kind") == "passage_reading":
                lines = payload.get("lines") or []
                passage_parts = []
                for idx, line in enumerate(lines, start=1):
                    line_text = (line.get("hanzi") or "").strip()
                    if not line_text:
                        continue
                    passage_parts.append(line_text)
                    key = line.get("audio_key") or f"audio/{q['id']}_l{idx}.mp3"
                    line["audio_key"] = key
                    rel = key[len("audio/"):] if key.startswith("audio/") else key
                    jobs.append((line_text, voice, os.path.join(OUT_DIR, rel), curriculum))
                if passage_parts:
                    key = payload.get("audio_key") or f"audio/{q['id']}_all.mp3"
                    payload["audio_key"] = key
                    rel = key[len("audio/"):] if key.startswith("audio/") else key
                    jobs.append(("".join(passage_parts), voice,
                                 os.path.join(OUT_DIR, rel), curriculum))

            if q.get("audio_only", False):
                q.pop("prompt_audio_key", None)
                continue

            prompt_text = payload.get("prompt", "").strip()
            if not prompt_text:
                continue
            prompt_rel = f"audio/prompt/{q['id']}.mp3"
            prompt_path = os.path.join(PROMPT_DIR, f"{q['id']}.mp3")
            q["prompt_audio_key"] = prompt_rel
            jobs.append((prompt_text, prompt_voice(prompt_text), prompt_path, curriculum))

    sem = asyncio.Semaphore(MAX_CONCURRENCY)
    stats = {"generated": 0, "failed": 0}

    async def run_job(text, voice, out_path, label):
        if os.path.exists(out_path) and os.path.getsize(out_path) > 0:
            return
        async with sem:
            print(f"[{label}] Generating {out_path} ({voice}): {text}", flush=True)
            success = await synthesize(edge_tts, text, voice, out_path)
            if success:
                stats["generated"] += 1
            else:
                stats["failed"] += 1
                print(f"  Warning: failed to generate {out_path}", flush=True)
            await asyncio.sleep(0.1)

    await asyncio.gather(*(run_job(*job) for job in jobs))

    with open(curriculum, "w", encoding="utf-8") as f:
        json.dump(lessons, f, ensure_ascii=False, indent=2)
    print(
        f"Done {curriculum}: generated {stats['generated']}, failed {stats['failed']}",
        flush=True,
    )
    return stats["failed"]


async def generate_all(banks):
    import edge_tts

    total_failed = 0
    for curriculum in banks:
        total_failed += await generate_bank(edge_tts, curriculum)
    print(f"All {len(banks)} banks processed, failed {total_failed}.", flush=True)


if __name__ == "__main__":
    asyncio.run(generate_all(resolve_banks(sys.argv[1:])))
