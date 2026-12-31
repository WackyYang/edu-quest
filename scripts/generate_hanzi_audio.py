#!/usr/bin/env python3
"""为汉字森林第一单元 100 字生成单字读音 MP3（assets/audio/hanzi/）。

用法：
    python3 scripts/generate_hanzi_audio.py
"""
import asyncio
import json
import os
import sys

STAGE1 = "assets/hanzi/stage1.json"
OUT_DIR = "assets/audio/hanzi"
VOICE = "zh-CN-XiaoxiaoNeural"
MAX_CONCURRENCY = 2


def slug(ch: str) -> str:
    return f"u{ord(ch):x}"


async def synthesize(edge_tts, text, out_path):
    for attempt in range(5):
        try:
            communicate = edge_tts.Communicate(text, VOICE, rate="-10%")
            await communicate.save(out_path)
            return True
        except Exception as e:
            print(f"  Attempt {attempt + 1} failed: {e}. Retrying...", flush=True)
            await asyncio.sleep(attempt + 1)
    return False


async def main():
    import edge_tts

    with open(STAGE1, encoding="utf-8") as f:
        entries = json.load(f)[:100]
    os.makedirs(OUT_DIR, exist_ok=True)
    sem = asyncio.Semaphore(MAX_CONCURRENCY)
    stats = {"generated": 0, "skipped": 0, "failed": 0}

    async def run(entry):
        ch = entry["c"]
        out_path = os.path.join(OUT_DIR, f"{slug(ch)}.mp3")
        if os.path.exists(out_path) and os.path.getsize(out_path) > 0:
            stats["skipped"] += 1
            return
        async with sem:
            ok = await synthesize(edge_tts, ch, out_path)
            if ok:
                stats["generated"] += 1
            else:
                stats["failed"] += 1
                print(f"  Warning: failed {ch} -> {out_path}", flush=True)
            await asyncio.sleep(0.05)

    await asyncio.gather(*(run(e) for e in entries))
    print(
        f"Done hanzi audio: generated {stats['generated']}, skipped {stats['skipped']}, failed {stats['failed']}"
    )
    return stats["failed"]


if __name__ == "__main__":
    failed = asyncio.run(main())
    sys.exit(1 if failed else 0)
