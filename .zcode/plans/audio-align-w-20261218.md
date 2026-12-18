# 任务记录：AUDIO-ALIGN-W（audio 台账轮 84·消费可写刀④＝静音带带界注记翻面·注记级零行为）

- 日期：2026-12-18；窗型：audio 线写码窗（调度派工·GLM-5.3-Flash）；模型口径按 2026-12-16 派窗令。
- 调度基点：HEAD≈ae66d5dd 后；开工 fetch＝ae66d5dda6ddb45d033fdfd0002b286a9fa961ce 同值（origin/main 一致）。

## 目标

消费 docs/tracks/tr-audio.md 可写刀④「静音带带界注记翻面」（12-18 AUDIO-OPENCHAIN-EV 台账轮 83 取证闭合挂刀·上游落库 80af2c4d）：world_build.rs step_9 带块注记「开跑站链（5）与 4.3/4.4 产品诊断站相对带界未证＝不入带」的「未证」翻已证，注记级对齐零行为。

## 证据 ID 与依赖

- 上游取证：80af2c4d（AUDIO-OPENCHAIN-EV·audio 台账轮 83）＝docs/evidence/e0279.md 消费注记二十①②③＋docs/evidence/e0231.md 核转注记＋evidence/parsers/probe_audio_openchain_ev_r83.py（38/38 双跑同哈希 37f1e4b0…）＋evidence/summaries/audio-openchain-host.txt（5193B 纯 LF）。
- 既有接线证据：E-0238（带宿主 extent [0x6f1c7fe0,0x6f1c83f6)）＋E-0211 J3＋E-0231 增补跳表行＋E-0338 G3（消费注记二十① 引用链）。
- 既有落码：c9361ce8（AUDIO-W13-SILENCE-W·audio 台账轮 82＝可写刀② 承载形乙＋step_9 带块接线＋audio_silence_band_e0279_r82 九向量）。

## 对账（开工第一步）

- 台账末节现读轮 83＝取轮 84 零撞号；`AUDIO-ALIGN-W` 全库零命中；可写刀④ 在档未消费零撞车。
- 上游 80af2c4d 在当前 main 可见；本任务面（可写刀④ 翻面）未被任何窗消费。
- 班中他窗在途 M 件＝零触碰零卷入：用户手开窗 render/battle 行为码面 windowed.rs／world_build.rs（+69 行·hunk @@971 launch_world 域＝与本窗带块注记区零重叠）／selection.rs／world_entry.rs／script.rs／objtxt_table_e0323.rs；另有 e0278.md M 与 render-sifld 两 ?? 件（render 窗在飞）。
- 目标哈希：Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（testdata/WarcraftIIIFrozenThrone/）动前实跑一致。

## 实现范围（零行为）

1. world_build.rs step_9 带块注记翻面（注释文本 2 行→5 行·逻辑零触碰）：
   - 旧：「…开跑站链（5）与 4.3/4.4 产品诊断站相对带界未证＝不入带（块界在此闭合）。」
   - 新：「…开跑站链（5）与 4.3/4.4 产品诊断站相对带界已证＝带外（E-0279 消费注记二十①·audio 台账轮 83：带宿主 FUN_6f1c7fe0 E8 全谱 58 目标∩开跑站链/记录流/暂停恢复/时钟泵 9 体＝∅＋E9 零＝结构性闭；块界在此闭合）。」
   - 协同写入形：他窗在途同件＝只动本窗注记行（其 diff 触及域零重叠）；提交走 BLOBFILE 自 HEAD blob＋本窗行（其窗后续提交自工作树携带本窗注记＝防陈旧基回滚·防卷入其在途行）。
2. docs/evidence/e0279.md 消费注记二十一（①翻面对拍②机械读数对拍③范围外候选登记·BLOBFILE 尾追加·单字面 CR 守恒 1）。
3. docs/EVIDENCE.md E-0279 开发行联动：迁 REPLKEY-FIX-W注九＋新增 ALIGN-W注二十一＝整格 89≤100（迁段定谳＝R82 登记迁段二笔〔TEAMCOLOR-W＋REPLKEY-FIX-W注九〕但 git -S 实证 REPLKEY-FIX-W注九 自 66847a80 入行后从未移除＝登记与实改不符；其原文已在 e0279.md「索引行迁移」节照录＝本窗补齐移除零信息损失）。
4. docs/tracks/tr-audio.md：可写刀④ 翻「已落码（audio R84…）」＋前沿行轮 84（纯 LF 1:1）。
5. .zcode/plans/audio-asset-ledger.md 轮 84 节尾追加（blob 纯 LF）。
6. 本任务记录新件。

## 验证结果（实际输出）

- 机械对拍：`python -I evidence/parsers/probe_audio_openchain_ev_r83.py`（--check 形·零写）＝**38/38 EXIT=0**（消费注记二十① 在档读数全复现）。
- audio 同域定向十一套件 **96/96 绿**：audio_silence_band_e0279_r82 9/9（V0–V8·V7 源面断言沿守）＋audio_backend_e0029_e0129 10＋audio_category_e0279 5＋audio_category_e0279b 7＋audio_e0129 4＋audio_pool_e0237_e0129 5＋audio_sm_console_e0279 9＋audio_splatkeys_e0279 28＋audio_variant_e0280 6＋soundinfo_animlookups_e0279 7＋soundinfo_e0279_e0280 6（首跑 evidence_index_format 既存红 fail-fast 截断 soundinfo 两套＝补跑全绿，日志 .local/audio-align-w/test1.log/test2.log）。
- evidence_index_format：换档验证（写 blob→跑→复原盘面）＝5/1 唯一红仍 E-0264 开发列 119 字（HEAD 既存·battle 域窗·不代修沿守）。口径注记＝整格断言为 for 循环内逐行 assert，E-0264 行序在前先 panic＝E-0279 行整格断言未被套件实跑遍历到；以同式机械复刻核（E-0279 开发列 `cells[3].chars().count()`＝89≤100·构造脚本断言内置）＋列内容_开发增补单段上限套件（独立 for·全行遍历）换档实跑通过＝本行各段 ≤45 机器证明。
- cargo check -p war3 --lib --bins：EXIT=0。
- rustfmt --edition 2021 --check world_build.rs：EXIT=0 CLEAN。
- **全量未跑（多窗口令）**——多窗并行期按 AGENTS.md 只跑本刀定向套件＋触及面 check。

## 未决项与移交

- 范围外候选：world_build.rs 站 5 注记「触发源未证=E-0231 新沿留」（step_9 开跑站链注释·带块注记之外另一面）＝e0231 核转注记「触发源臂闭合核转」既闭面措辞陈旧候选＝归 e0231 域消费窗（本刀零触碰零代修）。
- 沿留＝轮 83 沿留①–⑥原样：①读方两体体级（FUN_6f315d10/FUN_6f3298c0·表族 [0x6fbe5dd0/dd8]）UI 域按需；②产品忙位缺席面不造·与 E-0151 合并考量；③bit3 清掐样本/bit9 置重播既有未决；④E-0151 只登记不领；⑤menuflow 两 lib 测试补验归破编译修复窗；⑥站 5 触发源注记陈旧候选（归 e0231 域窗）。
- 可写刀④就此闭合；本刀落库即收班不自任接续〔落库即补位制〕。

## 红线自查

零 War3.exe 启动／attach／运行期探针；零视觉判读／OCR／图像生成；零新 REA job（纯消费已闭合证据）；零 unicorn/执行台；不覆盖他窗产出（他窗在途件零触碰零代修）；共享档全部 BLOBFILE 自 HEAD blob 现取现构＋显式 --base＋提交前重 fetch。
