#!/usr/bin/env node
// 一次性生成 assets/hanzi/stage{1,2,3}.json 与 NOTICE.md。
// 数据全部来自公开可溯源的数据源（见 NOTICE.md），生成产物随仓库提交；
// CI 不运行本脚本（需要联网下载原始数据）。
//
// 用法：node scripts/build_hanzi_table.mjs
// 缓存目录：默认 ~/.capy/work/hanzi-cache，可用 HANZI_CACHE 覆盖。

import fs from 'node:fs';
import path from 'node:path';
import os from 'node:os';
import zlib from 'node:zlib';
import crypto from 'node:crypto';
import { fileURLToPath } from 'node:url';

const ROOT = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const OUT_DIR = path.join(ROOT, 'assets', 'hanzi');
const CACHE = process.env.HANZI_CACHE || path.join(os.homedir(), '.capy', 'work', 'hanzi-cache');

const HANZI_REPO_COMMIT = '6970aa7e4030253e22accfa5297d7e292d75a597';
const FREQ_COMMIT = '8e72f289e9d2df48e59e90a1be627b485f864bf8';
const SOURCES = {
  base: {
    url: `https://raw.githubusercontent.com/zispace/hanzi-chars/${HANZI_REPO_COMMIT}/data-charlist/${encodeURIComponent('《义务教育语文课程》（2022年版）识字写字教学基本字表.txt')}`,
    file: 'base_300.txt',
  },
  table1: {
    url: `https://raw.githubusercontent.com/zispace/hanzi-chars/${HANZI_REPO_COMMIT}/data-charlist/${encodeURIComponent('《义务教育语文课程》（2022年版）常用字表一.txt')}`,
    file: 'table1_2500.txt',
  },
  table2: {
    url: `https://raw.githubusercontent.com/zispace/hanzi-chars/${HANZI_REPO_COMMIT}/data-charlist/${encodeURIComponent('《义务教育语文课程》（2022年版）常用字表二.txt')}`,
    file: 'table2_1000.txt',
  },
  freq: {
    url: `https://raw.githubusercontent.com/argb/hanzi-data/${FREQ_COMMIT}/${encodeURIComponent('现代汉语汉字频率表.csv')}`,
    file: 'freq.csv',
  },
  cedict: {
    url: 'https://www.mdbg.net/chinese/export/cedict/cedict_1_0_ts_utf-8_mdbg.txt.gz',
    file: 'cedict.txt.gz',
  },
  unihan: {
    url: 'https://www.unicode.org/Public/UCD/latest/ucd/Unihan.zip',
    file: 'Unihan.zip',
  },
};

async function fetchCached(src) {
  fs.mkdirSync(CACHE, { recursive: true });
  const dest = path.join(CACHE, src.file);
  if (!fs.existsSync(dest) || fs.statSync(dest).size === 0) {
    console.log(`[fetch] ${src.url}`);
    const res = await fetch(src.url);
    if (!res.ok) throw new Error(`下载失败 ${res.status}: ${src.url}`);
    const buf = Buffer.from(await res.arrayBuffer());
    fs.writeFileSync(dest, buf);
  }
  const buf = fs.readFileSync(dest);
  const sha256 = crypto.createHash('sha256').update(buf).digest('hex');
  return { buf, text: () => buf.toString('utf8'), sha256 };
}

function unzipEntry(zip, entryName) {
  let eocd = -1;
  for (let i = zip.length - 22; i >= Math.max(0, zip.length - 65557); i--) {
    if (zip.readUInt32LE(i) === 0x06054b50) {
      eocd = i;
      break;
    }
  }
  if (eocd < 0) throw new Error('不是有效的 zip');
  const count = zip.readUInt16LE(eocd + 10);
  let off = zip.readUInt32LE(eocd + 16);
  for (let i = 0; i < count; i++) {
    if (zip.readUInt32LE(off) !== 0x02014b50) throw new Error('zip 中央目录损坏');
    const method = zip.readUInt16LE(off + 10);
    const compSize = zip.readUInt32LE(off + 20);
    const nameLen = zip.readUInt16LE(off + 28);
    const extraLen = zip.readUInt16LE(off + 30);
    const commentLen = zip.readUInt16LE(off + 32);
    const lfhOff = zip.readUInt32LE(off + 42);
    const name = zip.subarray(off + 46, off + 46 + nameLen).toString('utf8');
    if (name === entryName) {
      const lNameLen = zip.readUInt16LE(lfhOff + 26);
      const lExtraLen = zip.readUInt16LE(lfhOff + 28);
      const dataStart = lfhOff + 30 + lNameLen + lExtraLen;
      const data = zip.subarray(dataStart, dataStart + compSize);
      return method === 0 ? data : zlib.inflateRawSync(data);
    }
    off += 46 + nameLen + extraLen + commentLen;
  }
  throw new Error(`zip 中找不到 ${entryName}`);
}

const isCjk = (ch) => /[\u4e00-\u9fff]/.test(ch);

function readCharTable(text) {
  const out = [];
  const seen = new Set();
  for (const raw of text.split(/\r?\n/)) {
    const line = raw.trim();
    if (!line || line.startsWith('#')) continue;
    const ch = Array.from(line)[0];
    if (ch && isCjk(ch) && !seen.has(ch)) {
      seen.add(ch);
      out.push(ch);
    }
  }
  return out;
}

function readFrequency(text) {
  const rank = new Map();
  const lines = text.replace(/^\uFEFF/, '').split(/\r?\n/);
  for (let i = 1; i < lines.length; i++) {
    const line = lines[i].trim();
    if (!line) continue;
    const cols = line.split(',');
    if (cols.length < 3) continue;
    const id = Number(cols[0]);
    const ch = cols[1];
    if (isCjk(ch) && Number.isFinite(id)) {
      if (!rank.has(ch) || id < rank.get(ch)) rank.set(ch, id);
    }
  }
  return rank;
}

function parseUnihan(readingsText, irgText) {
  const pinyin = new Map();
  const pinyinAll = new Map();
  const strokes = new Map();
  const radicalStroke = new Map();

  const addPy = (ch, py) => {
    const clean = String(py || '').trim();
    if (!clean) return;
    if (!pinyinAll.has(ch)) pinyinAll.set(ch, []);
    const arr = pinyinAll.get(ch);
    if (!arr.includes(clean)) arr.push(clean);
  };

  for (const line of readingsText.split(/\r?\n/)) {
    if (!line || line.startsWith('#')) continue;
    const [cp, field, ...rest] = line.split('\t');
    if (!cp.startsWith('U+')) continue;
    const ch = String.fromCodePoint(parseInt(cp.slice(2), 16));
    const value = rest.join('\t');
    if (field === 'kMandarin') {
      pinyin.set(ch, value.trim().split(/\s+/)[0]);
      addPy(ch, pinyin.get(ch));
    } else if (field === 'kHanyuPinyin') {
      for (const part of value.split(/[,\s]+/)) {
        const idx = part.lastIndexOf(':');
        if (idx >= 0) addPy(ch, part.slice(idx + 1));
      }
    }
  }

  for (const line of irgText.split(/\r?\n/)) {
    if (!line || line.startsWith('#')) continue;
    const [cp, field, value] = line.split('\t');
    if (!cp.startsWith('U+')) continue;
    const ch = String.fromCodePoint(parseInt(cp.slice(2), 16));
    if (field === 'kTotalStrokes') {
      const nums = value.trim().split(/\s+/).map(Number).filter((n) => Number.isFinite(n) && n > 0);
      if (nums.length) strokes.set(ch, nums[0]);
    } else if (field === 'kRSUnicode') {
      const m = /^(\d+)\./.exec(value.trim());
      if (m) radicalStroke.set(ch, Number(m[1]));
    }
  }

  for (const [ch, primary] of pinyin.entries()) {
    const arr = pinyinAll.get(ch) || [];
    const ordered = [primary, ...arr.filter((p) => p !== primary)];
    pinyinAll.set(ch, ordered);
  }
  return { pinyin, pinyinAll, strokes, radicalStroke };
}

function parseCedict(gz) {
  const text = zlib.gunzipSync(gz).toString('utf8');
  const lineRe = /^(\S+) (\S+) \[([^\]]+)\] \/(.*)\/$/;
  const words = new Map();
  const reject = [
    'surname',
    'variant of',
    'old variant',
    'used in',
    'see also',
    'abbr. for',
    'name of',
    'place name',
  ];
  for (const line of text.split(/\r?\n/)) {
    if (!line || line.startsWith('#')) continue;
    const m = lineRe.exec(line.trim());
    if (!m) continue;
    const simp = m[2];
    const defs = m[4];
    const chars = Array.from(simp);
    if (chars.length !== 2 || !chars.every(isCjk)) continue;
    const lower = defs.toLowerCase();
    if (reject.some((r) => lower.includes(r))) continue;
    for (let i = 0; i < 2; i++) {
      const ch = chars[i];
      if (!words.has(ch)) words.set(ch, []);
      words.get(ch).push({ word: simp, other: chars[1 - i], index: i, defs });
    }
  }
  return words;
}

// CC-CEDICT 中没有合适二字词的少量字，补充常见二字词（人工核对）。
const MANUAL_WORDS = {
  您: ['您好'],
  钠: ['钠灯'],
  矣: ['足矣'],
  艘: ['一艘'],
  嗡: ['嗡嗡'],
  皖: ['皖南'],
  喳: ['喳喳'],
};

function pickWords(ch, cedict, rank, commonSet) {
  const all = cedict.get(ch) || [];
  const common = all.filter((w) => commonSet.has(w.other));
  const score = (w) => {
    const a = rank.get(Array.from(w.word)[0]) ?? 99999;
    const b = rank.get(Array.from(w.word)[1]) ?? 99999;
    return (w.index === 0 ? 0 : 1) * 100000 + a + b;
  };
  const seen = new Set();
  const ordered = [...common, ...all]
    .filter((w) => {
      const cs = Array.from(w.word);
      if (cs[0] === cs[1]) return false;
      if (seen.has(w.word)) return false;
      seen.add(w.word);
      return true;
    })
    .sort((a, b) => score(a) - score(b));
  const picked = ordered.slice(0, 3).map((w) => w.word);
  if (picked.length) return picked;
  return MANUAL_WORDS[ch] || [];
}

async function main() {
  const [baseSrc, t1Src, t2Src, freqSrc, cedictSrc, unihanSrc] = await Promise.all([
    fetchCached(SOURCES.base),
    fetchCached(SOURCES.table1),
    fetchCached(SOURCES.table2),
    fetchCached(SOURCES.freq),
    fetchCached(SOURCES.cedict),
    fetchCached(SOURCES.unihan),
  ]);
  const base = readCharTable(baseSrc.text());
  const t1 = readCharTable(t1Src.text());
  const t2 = readCharTable(t2Src.text());
  const rank = readFrequency(freqSrc.text());
  const { pinyin, pinyinAll, strokes } = parseUnihan(
    unzipEntry(unihanSrc.buf, 'Unihan_Readings.txt').toString('utf8'),
    unzipEntry(unihanSrc.buf, 'Unihan_IRGSources.txt').toString('utf8'),
  );
  const cedict = parseCedict(cedictSrc.buf);

  console.log(`字表：基本字表 ${base.length}，字表一 ${t1.length}，字表二 ${t2.length}`);

  const byRank = (a, b) => (rank.get(a) ?? 99999) - (rank.get(b) ?? 99999);
  const baseSet = new Set(base);

  // 认字池：学段一 = 基本字表 300 + 字表一其余按字频前 1300
  const t1Rest = t1.filter((c) => !baseSet.has(c)).sort(byRank);
  const stage1 = [...base, ...t1Rest.slice(0, 1300)];
  const stage1Set = new Set(stage1);
  // 学段二 = 字表一其余按字频顺延 900
  const stage2 = t1Rest.slice(1300, 2200);
  const stage2Set = new Set(stage2);
  // 学段三 = 字表二（加字表一未分配字）按字频前 500
  const used = new Set([...stage1, ...stage2]);
  const stage3Pool = [...t2, ...t1Rest.slice(2200)].filter((c) => !used.has(c)).sort(byRank);
  const stage3 = stage3Pool.slice(0, 500);
  const stage3Set = new Set(stage3);

  // 会写池：学段一 = 基本字表 300 + 学段一其余按（笔画↑、字频↑）取 500
  const strokeOf = (c) => strokes.get(c) ?? 99;
  const write1Rest = stage1
    .filter((c) => !baseSet.has(c))
    .sort((a, b) => strokeOf(a) - strokeOf(b) || byRank(a, b));
  const write1 = [...base, ...write1Rest.slice(0, 500)];
  const write1Set = new Set(write1);
  // 学段二 = 学段一认字池未写字按字频取 800
  const write2 = stage1.filter((c) => !write1Set.has(c)).sort(byRank).slice(0, 800);
  const write2Set = new Set(write2);
  // 学段三 = 其余已认字（学段二 + 学段三）按字频取 900
  const write3 = [...stage1, ...stage2, ...stage3]
    .filter((c) => !write1Set.has(c) && !write2Set.has(c))
    .sort(byRank)
    .slice(0, 900);
  const write3Set = new Set(write3);

  const commonSet = new Set([...stage1, ...stage2, ...stage3]);
  const allEntries = [];
  const makeEntry = (c, stageR) => {
    const stageW = write1Set.has(c) ? 1 : write2Set.has(c) ? 2 : write3Set.has(c) ? 3 : 0;
    const words = pickWords(c, cedict, rank, commonSet);
    const py = pinyin.get(c) || '';
    const py_all = pinyinAll.get(c) || (py ? [py] : []);
    return {
      c,
      py,
      py_all,
      rank: rank.get(c) ?? 99999,
      stage_r: stageR,
      stage_w: stageW,
      strokes: strokes.get(c) ?? 0,
      words,
      hint: words.length ? `读作 ${py}，组词：${words.join('、')}` : `读作 ${py}`,
    };
  };
  for (const c of stage1) allEntries.push(makeEntry(c, 1));
  for (const c of stage2) allEntries.push(makeEntry(c, 2));
  for (const c of stage3) allEntries.push(makeEntry(c, 3));

  // 校验生成结果
  const problems = [];
  if (stage1.length !== 1600) problems.push(`学段一 ${stage1.length} != 1600`);
  if (stage2.length !== 900) problems.push(`学段二 ${stage2.length} != 900`);
  if (stage3.length !== 500) problems.push(`学段三 ${stage3.length} != 500`);
  const cumR = [1, 2, 3].map((s) => allEntries.filter((e) => e.stage_r <= s).length);
  if (cumR.join(',') !== '1600,2500,3000') problems.push(`认识累计 ${cumR}`);
  const cumW = [1, 2, 3].map((s) => allEntries.filter((e) => e.stage_w > 0 && e.stage_w <= s).length);
  if (cumW.join(',') !== '800,1600,2500') problems.push(`会写累计 ${cumW}`);
  if (new Set(allEntries.map((e) => e.c)).size !== 3000) problems.push('存在重复字');
  for (const e of allEntries) {
    if (!e.py) problems.push(`${e.c} 缺少拼音`);
    if (!e.words.length || e.words.some((w) => Array.from(w).length !== 2 || !w.includes(e.c))) {
      problems.push(`${e.c} 组词不合法: ${e.words.join(',')}`);
    }
    if (!(e.strokes >= 1 && e.strokes <= 30)) problems.push(`${e.c} 笔画数异常: ${e.strokes}`);
  }
  if (problems.length) {
    console.error('生成校验失败：');
    for (const p of problems.slice(0, 30)) console.error(' -', p);
    process.exit(1);
  }

  fs.mkdirSync(OUT_DIR, { recursive: true });
  const clean = (list) => list.map((e) => ({ ...e, words: e.words.length ? e.words : [] }));
  const files = [
    ['stage1.json', allEntries.filter((e) => e.stage_r === 1)],
    ['stage2.json', allEntries.filter((e) => e.stage_r === 2)],
    ['stage3.json', allEntries.filter((e) => e.stage_r === 3)],
  ];
  for (const [name, list] of files) {
    const json = JSON.stringify(clean(list));
    fs.writeFileSync(path.join(OUT_DIR, name), json, 'utf8');
    console.log(`${name}: ${list.length} 字, ${(Buffer.byteLength(json) / 1024).toFixed(1)} KB`);
  }

  const notice = `# 汉字字表数据来源与许可（assets/hanzi）

由 \`scripts/build_hanzi_table.mjs\` 生成（生成日期：${new Date().toISOString().slice(0, 10)}），生成结果随仓库提交，CI 不运行联网脚本。

## 字表范围（认识 1600 / 2500 / 3000，会写 800 / 1600 / 2500）

- **字集来源**：中华人民共和国教育部《义务教育语文课程标准（2022 年版）》
  - 附录 4《识字、写字教学基本字表》300 字（先认先写）
  - 附录 5《义务教育语文课程常用字表》字表一 2500 字、字表二 1000 字
  - 官方 PDF：<http://www.moe.gov.cn:8080/srcsite/A26/s8001/202204/W020220420582344386456.pdf>
  - 转录核对：<https://github.com/zispace/hanzi-chars>（commit \`${HANZI_REPO_COMMIT}\`），仅取字表这一事实；本仓库只提交推导后的字表数据。
- **推导规则**：
  - 第一学段（认识 1600 / 会写 800）：认识 = 基本字表 300 + 字表一其余按字频前 1300；会写 = 基本字表 300 + 其余按笔画数升序、字频降序取 500。
  - 第二学段（认识 2500 / 会写 1600）：认识 = 字表一其余按字频顺延 900；会写 = 第一学段已认未写按字频取 800。
  - 第三学段（认识 3000 / 会写 2500）：认识 = 字表二（含字表一未分配字）按字频前 500；会写 = 已认未写按字频取 900。
  - 会写 ⊆ 认识；\`stage_w = 0\` 表示 3000 认字中最终不要求会写的 500 字。

## 第三方数据与许可

- **字频排序**：现代汉语汉字频率表，来自 <https://github.com/argb/hanzi-data>（commit \`${FREQ_COMMIT}\`，MIT License）。
  数据整理自中华语文网语料库字频统计。
- **拼音（含多音字）与笔画数**：Unicode Han Database (Unihan) 的 \`kMandarin\`、\`kHanyuPinyin\`、\`kTotalStrokes\`，
  <https://www.unicode.org/Public/UCD/latest/ucd/Unihan.zip>，Unicode License v3（<https://www.unicode.org/license.txt>）。
- **例词**：CC-CEDICT <https://www.mdbg.net/chinese/dictionary?page=cedict>，许可 CC BY-SA 4.0
  （<https://creativecommons.org/licenses/by-sa/4.0/>）。本仓库的 \`words\` 字段是 CC-CEDICT 的衍生词表，同样按 CC BY-SA 4.0 提供；
  该许可只约束这份词表数据，不传染应用代码。
- **描红笔顺字形**：前端描红使用 hanzi-writer-data 2.0.1（经 jsDelivr CDN 加载），源自 Make Me a Hanzi / 文鼎楷体，
  遵循 Arphic Public License（<https://github.com/chanind/hanzi-writer-data/blob/master/ARPHICPL.TXT>）。
  使用或分发本项目时请保留本署名与许可说明。
- **教学顺序参考**：统编小学语文教材识字表（人民教育出版社），仅用于设计参考，未将教材字表提交进仓库。

## 原始数据校验值（sha256）

${[
    ['基本字表 300', baseSrc],
    ['字表一 2500', t1Src],
    ['字表二 1000', t2Src],
    ['字频表', freqSrc],
    ['CC-CEDICT', cedictSrc],
    ['Unihan.zip', unihanSrc],
  ]
    .map(([label, src]) => `- ${label}: \`${src.sha256}\``)
    .join('\n')}
`;
  fs.writeFileSync(path.join(OUT_DIR, 'NOTICE.md'), notice, 'utf8');
  console.log('生成完成：', OUT_DIR);
}

main().catch((err) => {
  console.error(err);
  process.exit(1);
});
