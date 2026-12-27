#!/usr/bin/env python3
"""
将 GitHub 开源 K12 知识点 JSON（如 mmlong818/k12-knowledge-points 或
xiaoyang111222/cn-math-taxonomy）映射为星芽学堂（edu-quest）的一至六年级课程骨架 JSON。

用法：
    python3 scripts/import_k12_kg.py --input raw_kg.json --output assets/curriculum/kg_skeleton.json
"""
import argparse
import json
import os
import sys

SUBJECT_MAP = {
    "拼音": "pinyin",
    "语文": "chinese",
    "英语": "english",
    "数学": "math",
    "pinyin": "pinyin",
    "chinese": "chinese",
    "english": "english",
    "math": "math",
}


def normalize_node(raw: dict, idx: int) -> dict | None:
    subj_raw = str(raw.get("subject", "")).strip()
    subject = SUBJECT_MAP.get(subj_raw)
    if not subject:
        return None

    grade = int(raw.get("grade", 1))
    if not (1 <= grade <= 6):
        return None

    semester = int(raw.get("semester", 1))
    node_id = str(raw.get("id") or f"g{grade}_s{semester}_{subject}_{idx:03d}")
    title = str(raw.get("name") or raw.get("title") or "").strip()
    if not title:
        return None

    return {
        "id": node_id,
        "subject": subject,
        "grade": grade,
        "semester": semester,
        "title": title,
        "subtitle": str(raw.get("description") or raw.get("chapter") or "待补充题目"),
        "xp": 25,
        "prereqs": [str(p) for p in raw.get("prereqs", []) if p],
        "questions": [],
    }


def main():
    parser = argparse.ArgumentParser(description="Import K12 knowledge graph JSON into edu-quest lesson skeleton")
    parser.add_argument("--input", required=True, help="Path to open-source knowledge graph JSON")
    parser.add_argument("--output", default="assets/curriculum/kg_skeleton.json", help="Output skeleton path")
    args = parser.parse_args()

    if not os.path.exists(args.input):
        print(f"Input file not found: {args.input}", file=sys.stderr)
        sys.exit(1)

    with open(args.input, encoding="utf-8") as f:
        data = json.load(f)

    items = data if isinstance(data, list) else data.get("nodes", data.get("knowledge_points", []))
    nodes = []
    for idx, raw in enumerate(items, start=1):
        if isinstance(raw, dict):
            node = normalize_node(raw, idx)
            if node:
                nodes.append(node)

    os.makedirs(os.path.dirname(args.output) or ".", exist_ok=True)
    with open(args.output, "w", encoding="utf-8") as f:
        json.dump(nodes, f, ensure_ascii=False, indent=2)

    print(f"OK: converted {len(nodes)} primary-school nodes -> {args.output}")


if __name__ == "__main__":
    main()
