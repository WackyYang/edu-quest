#!/usr/bin/env python3
"""
批量从题库 JSON 生成标准发音 MP3 音频。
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

VOICE_MAP = {
    "zh-CN": "zh-CN-XiaoxiaoNeural",  # 亲切清晰的中文女声
    "en-US": "en-US-AriaNeural",      # 自然的英文美音
}


def resolve_banks(argv):
    if argv:
        return argv
    return sorted(glob.glob(DEFAULT_PATTERN))


async def generate_bank(edge_tts, curriculum):
    os.makedirs(OUT_DIR, exist_ok=True)
    with open(curriculum, encoding="utf-8") as f:
        lessons = json.load(f)

    generated = 0
    failed = 0
    for lesson in lessons:
        for q in lesson["questions"]:
            text = q.get("speak_text")
            if not text:
                continue
            lang = q.get("speak_lang", "zh-CN")
            voice = VOICE_MAP.get(lang, "zh-CN-XiaoxiaoNeural")
            out_path = os.path.join(OUT_DIR, f"{q['id']}.mp3")
            q["audio_key"] = f"audio/{q['id']}.mp3"
            if os.path.exists(out_path) and os.path.getsize(out_path) > 0:
                continue

            print(f"[{curriculum}] Generating {out_path} ({voice}): {text}")
            success = False
            for attempt in range(5):
                try:
                    communicate = edge_tts.Communicate(text, voice, rate="-8%")
                    await communicate.save(out_path)
                    success = True
                    break
                except Exception as e:
                    print(f"  Attempt {attempt+1} failed: {e}. Retrying in {attempt+1}s...")
                    await asyncio.sleep(attempt + 1)

            if success:
                generated += 1
            else:
                failed += 1
                print(f"  Warning: failed to generate {out_path}")
            await asyncio.sleep(0.3)

    with open(curriculum, "w", encoding="utf-8") as f:
        json.dump(lessons, f, ensure_ascii=False, indent=2)
    print(f"Done {curriculum}: generated {generated}, failed {failed}")
    return failed


async def generate_all(banks):
    import edge_tts

    total_failed = 0
    for curriculum in banks:
        total_failed += await generate_bank(edge_tts, curriculum)
    print(f"All {len(banks)} banks processed, failed {total_failed}.")


if __name__ == "__main__":
    asyncio.run(generate_all(resolve_banks(sys.argv[1:])))
