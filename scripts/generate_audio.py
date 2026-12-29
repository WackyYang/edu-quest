#!/usr/bin/env python3
"""
批量从 assets/curriculum/g1_s1.json 生成标准发音 MP3 音频。
用法（本地安装依赖后运行）：
    pip install edge-tts
    python3 scripts/generate_audio.py
"""
import asyncio
import json
import os

CURRICULUM = "assets/curriculum/g1_s1.json"
OUT_DIR = "assets/audio"

VOICE_MAP = {
    "zh-CN": "zh-CN-XiaoxiaoNeural",  # 亲切清晰的中文女声
    "en-US": "en-US-AriaNeural",      # 自然的英文美音
}


async def generate_all():
    import edge_tts

    os.makedirs(OUT_DIR, exist_ok=True)
    with open(CURRICULUM, encoding="utf-8") as f:
        lessons = json.load(f)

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

            print(f"Generating {out_path} ({voice}): {text}")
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

            if not success:
                print(f"  Warning: failed to generate {out_path}")
            await asyncio.sleep(0.3)

    with open(CURRICULUM, "w", encoding="utf-8") as f:
        json.dump(lessons, f, ensure_ascii=False, indent=2)
    print("Done! All audio files generated and audio_key written back.")


if __name__ == "__main__":
    asyncio.run(generate_all())
