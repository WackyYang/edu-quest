#!/usr/bin/env python3
"""
将 GitHub 开源 K12 知识点 JSON（如 mmlong818/k12-knowledge-points）映射为
星芽学堂（edu-quest）的课程骨架 JSON。

支持两种用法：

1. 直接转换知识点文件（兼容旧的简化格式与 mmlong818/k12-knowledge-points 格式）：
    python3 scripts/import_k12_kg.py --input raw_kg.json --output assets/curriculum/kg_skeleton.json

2. 按人工整理的单元大纲（outline_g1_g2.json）把知识点挂到单元下：
    python3 scripts/import_k12_kg.py \\
        --input path/to/k12-knowledge-points/split/小学 \\
        --outline assets/curriculum/outline_g1_g2.json \\
        --output assets/curriculum/kg_skeleton.json

说明：
- mmlong818/k12-knowledge-points 的小学部分只覆盖语文/数学/英语（英语为三年级起点），
  没有拼音学科，也没有一、二年级英语；这些单元在 outline 中标记为 source=curated，
  由人工按人教版单元顺序整理，不伪装成来自知识图谱。
- 知识点按 textbooks[].grade / textbooks[].volume 归属到年级学期，可按 --min-confidence 过滤。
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

GRADE_MAP = {
    "一年级": 1,
    "二年级": 2,
    "三年级": 3,
    "四年级": 4,
    "五年级": 5,
    "六年级": 6,
}

SEMESTER_MAP = {
    "上册": 1,
    "上学期": 1,
    "第一学期": 1,
    "下册": 2,
    "下学期": 2,
    "第二学期": 2,
    "全一册": 1,
}


def parse_grade(value):
    if isinstance(value, (int, float)):
        grade = int(value)
        return grade if 1 <= grade <= 6 else None
    text = str(value or "").strip()
    if text in GRADE_MAP:
        return GRADE_MAP[text]
    if text.isdigit() and 1 <= int(text) <= 6:
        return int(text)
    return None


def parse_semester(value):
    if isinstance(value, (int, float)):
        semester = int(value)
        return semester if 1 <= semester <= 2 else None
    text = str(value or "").strip()
    if text in SEMESTER_MAP:
        return SEMESTER_MAP[text]
    if text.isdigit() and 1 <= int(text) <= 2:
        return int(text)
    return None


def chapter_text(textbooks):
    parts = []
    for tb in textbooks or []:
        if not isinstance(tb, dict):
            continue
        path = tb.get("chapter_path")
        if isinstance(path, list):
            parts.append("/".join(str(p) for p in path))
        elif path:
            parts.append(str(path))
        if tb.get("textbook_title"):
            parts.append(str(tb["textbook_title"]))
    return " ".join(parts)


def expand_raw(raw):
    """把单条原始知识点展开为 (年级, 学期) 明确的一条或多条记录。"""
    subject = SUBJECT_MAP.get(str(raw.get("subject", "")).strip())
    if not subject:
        return []
    title = str(raw.get("canonical_name") or raw.get("name") or raw.get("title") or "").strip()
    if not title:
        return []

    placements = set()
    direct_grade = parse_grade(raw.get("grade"))
    direct_semester = parse_semester(raw.get("semester"))
    if direct_grade and direct_semester:
        placements.add((direct_grade, direct_semester))
    for tb in raw.get("textbooks") or []:
        if not isinstance(tb, dict):
            continue
        grade = parse_grade(tb.get("grade"))
        semester = parse_semester(tb.get("volume"))
        if grade and semester:
            placements.add((grade, semester))
    if not placements:
        for g in raw.get("grades") or []:
            grade = parse_grade(g)
            if grade:
                placements.add((grade, direct_semester or 1))

    confidence = raw.get("confidence")
    if "confidence" not in raw:
        confidence = 1.0
    else:
        try:
            confidence = float(confidence) if confidence is not None else 0.0
        except (TypeError, ValueError):
            confidence = 0.0

    record = {
        "id": str(raw.get("id") or ""),
        "subject": subject,
        "title": title,
        "subtitle": str(raw.get("description") or raw.get("summary") or "").strip(),
        "chapters": chapter_text(raw.get("textbooks")),
        "confidence": confidence,
        "prereqs": [str(p) for p in raw.get("prereqs", []) if p],
    }
    return [dict(record, grade=g, semester=s) for g, s in sorted(placements)]


def load_documents(paths):
    documents = []
    for path in paths:
        if os.path.isdir(path):
            for root, _dirs, files in os.walk(path):
                for name in sorted(files):
                    if name.endswith(".json") and name != "index.json":
                        with open(os.path.join(root, name), encoding="utf-8") as f:
                            documents.append(json.load(f))
        elif os.path.exists(path):
            with open(path, encoding="utf-8") as f:
                documents.append(json.load(f))
        else:
            print(f"Input file not found: {path}", file=sys.stderr)
            sys.exit(1)
    return documents


def collect_kps(documents, min_confidence):
    kps = []
    for doc in documents:
        if isinstance(doc, list):
            items = doc
        elif isinstance(doc, dict):
            items = doc.get("knowledge_points") or doc.get("nodes") or []
        else:
            continue
        for raw in items:
            if not isinstance(raw, dict):
                continue
            for record in expand_raw(raw):
                if record["confidence"] >= min_confidence:
                    kps.append(record)
    return kps


def build_from_outline(outline, kps, max_kps):
    skeleton = []
    for unit in outline:
        subject = unit.get("subject")
        grade = parse_grade(unit.get("grade"))
        semester = parse_semester(unit.get("semester"))
        keywords = [str(k).lower() for k in unit.get("keywords", []) if k]
        matched = []
        seen = set()
        for kp in kps:
            if kp["subject"] != subject or kp["grade"] != grade or kp["semester"] != semester:
                continue
            haystack = f"{kp['title']} {kp['chapters']}".lower()
            if any(kw in haystack for kw in keywords):
                if kp["title"] in seen:
                    continue
                seen.add(kp["title"])
                matched.append(kp)
        matched.sort(key=lambda k: (-k["confidence"], k["title"]))
        matched = matched[:max_kps]
        skeleton.append(
            {
                "id": unit["id"],
                "subject": subject,
                "grade": grade,
                "semester": semester,
                "title": unit.get("title", ""),
                "subtitle": unit.get("subtitle", ""),
                "source": unit.get("source", "kg+curated"),
                "prereqs": [str(p) for p in unit.get("prereqs", []) if p],
                "knowledge_points": [k["title"] for k in matched],
            }
        )
    return skeleton


def build_from_kps(kps):
    nodes = []
    for idx, kp in enumerate(kps, start=1):
        nodes.append(
            {
                "id": f"g{kp['grade']}_s{kp['semester']}_{kp['subject']}_{idx:03d}",
                "subject": kp["subject"],
                "grade": kp["grade"],
                "semester": kp["semester"],
                "title": kp["title"],
                "subtitle": kp["subtitle"] or "待补充题目",
                "source": "k12-knowledge-points",
                "prereqs": kp["prereqs"],
                "knowledge_points": [kp["title"]],
            }
        )
    return nodes


def main():
    parser = argparse.ArgumentParser(
        description="Import K12 knowledge graph JSON into the edu-quest lesson skeleton"
    )
    parser.add_argument(
        "--input",
        action="append",
        default=[],
        help="Path to an open-source knowledge graph JSON file or directory (repeatable)",
    )
    parser.add_argument(
        "--outline",
        help="Curated unit outline JSON (e.g. assets/curriculum/outline_g1_g2.json)",
    )
    parser.add_argument(
        "--output",
        default="assets/curriculum/kg_skeleton.json",
        help="Output skeleton path",
    )
    parser.add_argument(
        "--min-confidence",
        type=float,
        default=0.8,
        help="Only keep knowledge points with confidence >= this value (default 0.8)",
    )
    parser.add_argument(
        "--max-kps-per-unit",
        type=int,
        default=12,
        help="Cap knowledge points attached to each outline unit (default 12)",
    )
    args = parser.parse_args()

    if not args.input and not args.outline:
        parser.error("至少需要 --input 或 --outline 之一")

    documents = load_documents(args.input) if args.input else []
    kps = collect_kps(documents, args.min_confidence)

    if args.outline:
        if not os.path.exists(args.outline):
            print(f"Outline file not found: {args.outline}", file=sys.stderr)
            sys.exit(1)
        with open(args.outline, encoding="utf-8") as f:
            outline = json.load(f)
        nodes = build_from_outline(outline, kps, args.max_kps_per_unit)
        matched_units = sum(1 for n in nodes if n["knowledge_points"])
        print(
            f"OK: {len(nodes)} outline units, {matched_units} with KG knowledge points "
            f"({len(kps)} normalized KPs loaded, min-confidence={args.min_confidence})"
        )
    else:
        nodes = build_from_kps(kps)
        print(f"OK: converted {len(nodes)} primary-school KPs")

    os.makedirs(os.path.dirname(args.output) or ".", exist_ok=True)
    with open(args.output, "w", encoding="utf-8") as f:
        json.dump(nodes, f, ensure_ascii=False, indent=2)
        f.write("\n")
    print(f"-> {args.output}")


if __name__ == "__main__":
    main()
