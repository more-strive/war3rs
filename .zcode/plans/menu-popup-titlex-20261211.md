# 任务记录：menu-popup-titlex（E-0339 下拉标题文字原点位移链·用户报障定因＋消费窗）

日期：2026-12-11。轨道＝菜单线（TR-FONT/TR-GLUE 交界，字号链域）；台账＝菜单台账 R183。

## 目标

用户当面报障「左侧下拉选择的按钮上面的文字太靠近左边了」（屏 3 Options 图像页；截图仅作报障定位）。定因＋落码修复＋取证补洞（两浮点对属性的定义侧归属从未逐指令钉）。

## 证据 ID 与依赖

- 新 E-ID：**E-0339**（`docs/evidence/e0339.md`，事实①–⑤／勘正表／契约 C1–C5／验收向量；探针 `evidence/parsers/probe_e0339_text_origin_offset.py` 73/73，摘要 `evidence/summaries/e0339-text-origin-offset.txt` sha256 `1c7185bc…e7e4` 双跑同哈希）。
- 查库命中即引：E-0334③⑥⑧（标题模板语料／ctor JustV）、E-0315④（标题链）、E-0275④⑥（APPLY 序／名效倒挂〔本刀作废〕）、E-0224①②④（原语／字段域／槽66 原点式）、E-0234①（阴影发射）、E-0325 增补四（阴影对消费链）、E-0079（关键字字典）、E-0130（语料基线）、E-0325f 装配（执行台 rig）。
- 资源：E-0130 基线两档 MPQ（哈希门全绿）；零 REA job（全部面字节级可证＋执行台可跑，EV3/EV5 先例）；零 War3.exe 启动/attach；零运行期探针。

## 勘正（对既档）

E-0275⑥／E-0224② 勘误二「名效倒挂」作废——引擎语义与属性名一致：`FontJustificationOffset`(0x172)→def+0x1e0/+0x1e4→APPLY `&8`→rt+0x208/+0x20c＝整段文字原点位移；`FontShadowOffset`(0x174)→def+0x1d8/+0x1dc→APPLY `&0x90`→rt+0x210/+0x214＝阴影拷贝位移。E-0224④ 槽66 原点式 x/y 轴标勘正。两归属档各追加勘正注记（CRLF 追加，原文不改写）；E-0325 增补五在途件（e0325.md 他窗 M 状态）未触，归属注记归该窗。

## 实现范围（落码）

1. `render/frameui/text.rs`：`justification_offset_e0339`（解析）＋`justification_anchor_rect_e0339`（锚矩形平移纯核）；`shadow_offset_e0234` 注记勘正。
2. `render/atlas/emit.rs`：`TextParams.just_offset`＋`text_params_for` 读属性＋`emit_frame` 出字锚矩形平移（Options 下拉标题左内缩 10px@800×600；Campaign 族 15px）。
3. 注册表/常量勘正：`fdf/fields/text_apply.rs`（TEXT_FONT_FIELDS 两行＋TEXT_APPLY_ORDER 两名＋头注）、`font/statecolor.rs`（RT_JUSTOFF_OFFS/RT_SHADOW_OFFSET_OFFS 归位＋SET_ORIGIN_OFFSET_FN/SET_SHADOW_COPY_FN）、`fdf/fields/masks.rs`（MASK_SETTERS 两行 attr）、`fdf/value.rs`（BLOCK_FONT_CASES 注记）。
4. 测试：新套件 `menu_text_origin_e0339` 6 测；`menu_text_emission_e0315` T3 期望接 C3；`fdf_fontfields_e0224` 影支期望＋新测；`font_shadow_e0234` 头注。
行为对拍锚＝E-0339 事实④ 执行台向量（原点 x＝左沿＋0.01×帧尺度；阴影位移对只进 `FUN_6f17f660` 调用）。

## 未决项

E-0339 未决 1–4 原样移交：①原点像素落位取整（设备带归一未逐体；非整数倍视口差）；②帧尺度≠1 产品不建模；③直接出字站（HUD/runtime 直发/展开项/editbox）逐站未核（展开项＝CListBoxItem 零内缩写方维持；带该属性的 HUD 域 FDF 归对局线）；④运行期像素一致性（本机运行归用户）。E-0325 增补五的「名效倒挂」归属勘正注记归该窗。

## 验证结果（定向；全量未跑〔多窗口令 2026-12-05〕）

- `.local/run_test_temp.sh`（隔离通道，`--features render,fontraster`）实际输出：新套件 6/6；触及三件 menu_text_emission_e0315 8/8／fdf_fontfields_e0224 7/7／font_shadow_e0234 4/4；同域回归 20 套全绿（7/4/11/7/21/3/5/5/2/9/11/8/7/5/6/5/5/7/4/4）＝24 套 161/0；evidence_index_format 6/6。menu_lan_e0325 批内首跑 BUILD-FAIL（stderr 被脚本吞、不可考），复跑 --no-run EXIT=0＋8/8 绿＝构建噪声登记。
- `cargo check -p war3 --features render,fontraster`（lib＋触及 targets）EXIT=0；零本窗告警（lib 唯一告警＝prmaps_patrol.rs erefs＝HEAD 既有）。
- 触及 11 件 rustfmt 幂等；行尾守恒（CRLF 件盘面纯 CRLF＝检出形，blob 归 LF；新件纯 LF；e0275/e0224 勘正注记 CRLF 追加）。
- `--all-targets` 下 death_source_e0263/melee_stopmap_e0269 HEAD 即编译红（TriggerJournalOp 三新变体未入 match；对局线在途域，非本窗面，不代修）。

## 班中实录

- 探针首跑 56 过 17 红，六类机械修正后 73/73（序钉漏序言/中间指令、own_props 首 `{`、嵌套 Frame 头并段、PopupTitleFrame 被 Frame 前缀判别误吞、影支脏位期望、有效源件数 93→88〔同名覆盖 9〕）。
- 新套件首跑 T6 一红＝测试自身两处（未接真测回调→两路几何不一致；出字镜像按帧名取节点→须改全部同名模板节点），产品码零回改。
- 班中并行窗落库四提交（WSIM-W2/WSIM-EV5/MENU-EV16/FONT-EV5），开工读数与收刀基线以收刀时 HEAD `4c1abb09` 为准；开工基线 2f304abf 核符两哈希。
- 号位：菜单台账实读末节 R182（MENU-EV16 已落库）顺延取 R183。

## 文件域

源码七件＋测试四件＋evidence 三件（probe/摘要/e0339.md 新档）＋EVIDENCE.md（索引行/计数/E-0224·E-0275 增补 token）＋e0275.md/e0224.md（勘正注记）＋tr-font.md＋台账 R183 节＋本记录。他窗在途件零触碰（cornerseq/maplist/editbox/e0231/e0250/e0267/e0325/battle 台账/wsim-ev5 记录/ws16 系列/loadchain-accept×2/menu-lobby-textx）。
