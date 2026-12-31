# 汉字字表数据来源与许可（assets/hanzi）

由 `scripts/build_hanzi_table.mjs` 生成（生成日期：2026-12-31），生成结果随仓库提交，CI 不运行联网脚本。

## 字表范围（认识 1600 / 2500 / 3000，会写 800 / 1600 / 2500）

- **字集来源**：中华人民共和国教育部《义务教育语文课程标准（2022 年版）》
  - 附录 4《识字、写字教学基本字表》300 字（先认先写）
  - 附录 5《义务教育语文课程常用字表》字表一 2500 字、字表二 1000 字
  - 官方 PDF：<http://www.moe.gov.cn:8080/srcsite/A26/s8001/202204/W020220420582344386456.pdf>
  - 转录核对：<https://github.com/zispace/hanzi-chars>（commit `6970aa7e4030253e22accfa5297d7e292d75a597`），仅取字表这一事实；本仓库只提交推导后的字表数据。
- **推导规则**：
  - 第一学段（认识 1600 / 会写 800）：认识 = 基本字表 300 + 字表一其余按字频前 1300；会写 = 基本字表 300 + 其余按笔画数升序、字频降序取 500。
  - 第二学段（认识 2500 / 会写 1600）：认识 = 字表一其余按字频顺延 900；会写 = 第一学段已认未写按字频取 800。
  - 第三学段（认识 3000 / 会写 2500）：认识 = 字表二（含字表一未分配字）按字频前 500；会写 = 已认未写按字频取 900。
  - 会写 ⊆ 认识；`stage_w = 0` 表示 3000 认字中最终不要求会写的 500 字。

## 第三方数据与许可

- **字频排序**：现代汉语汉字频率表，来自 <https://github.com/argb/hanzi-data>（commit `8e72f289e9d2df48e59e90a1be627b485f864bf8`，MIT License）。
  数据整理自中华语文网语料库字频统计。
- **拼音（含多音字）与笔画数**：Unicode Han Database (Unihan) 的 `kMandarin`、`kHanyuPinyin`、`kTotalStrokes`，
  <https://www.unicode.org/Public/UCD/latest/ucd/Unihan.zip>，Unicode License v3（<https://www.unicode.org/license.txt>）。
- **例词**：CC-CEDICT <https://www.mdbg.net/chinese/dictionary?page=cedict>，许可 CC BY-SA 4.0
  （<https://creativecommons.org/licenses/by-sa/4.0/>）。本仓库的 `words` 字段是 CC-CEDICT 的衍生词表，同样按 CC BY-SA 4.0 提供；
  该许可只约束这份词表数据，不传染应用代码。
- **描红笔顺字形**：前端描红使用 hanzi-writer-data 2.0.1（经 jsDelivr CDN 加载），源自 Make Me a Hanzi / 文鼎楷体，
  遵循 Arphic Public License（<https://github.com/chanind/hanzi-writer-data/blob/master/ARPHICPL.TXT>）。
  使用或分发本项目时请保留本署名与许可说明。
- **教学顺序参考**：统编小学语文教材识字表（人民教育出版社），仅用于设计参考，未将教材字表提交进仓库。

## 原始数据校验值（sha256）

- 基本字表 300: `5a932c5f898ee09220618b55bfa94ee61597d2d045f9c3a06dcf7ab4c43c0000`
- 字表一 2500: `cbcc193eb270af7327a4d930d716a936b849120155f5a3ed43d16f715ac6f4c9`
- 字表二 1000: `d97e48fa0e76a1c02b7d59ef3f6d4781c51ee00edb9f88740f9c91a1830b4952`
- 字频表: `e61420b909b7b39876e5ff0840513184debbbab44c7f2bbfcf0f839ca79c1f83`
- CC-CEDICT: `904fe352d10764ee583ea28d1b08bf142c95fba5c6c227e4cc70cf761ea547c2`
- Unihan.zip: `4c93ea9c1f636451729a840978f1667a53886af37ba854fdcce109721c63d43e`
