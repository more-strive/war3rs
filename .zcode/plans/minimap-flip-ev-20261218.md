# MINIMAP-FLIP-EV 任务记录（2026-12-18·battle 台账 R480·纯取证零码）

## 目标

R469 沿留②「CMinimap 祖先链翻转位（+0xc bit3）状态与走查翻译域」（§A 沿留②·原属 OS-PKT-UPSTREAM/NORMBOX 世系未及面）余面闭合：写方（置位方/传播方/清除方全编码形）、状态语义终形、走查翻译域既档 join 复钉。零桥 capstone＋PE 直读；零 REA job（桥冷）零 War3.exe 启动/attach 零运行期探针 零视觉判读 零 unicorn/执行台；不写行为代码。

## 开工对账（关键实录）

- 前身窗 sess_666a859b（DOTA-NORMBOX-W·任务书称「已判死」）实况＝**needs_attention·runtime_command_125 卡待批执行·非卸出**（记忆追加⑦形态；updatedAt 停 2026-12-17T16:05Z 约 8 小时未前移）。处置照追加⑦：不 InterruptSession 不代批；本刀落库后 SendToSession 核转通知；收班简报列「该待批卡需用户处置」。
- 台账取号：快照末节 R476→初取 R477→班中 DOTA-CINEGATE-EV6（R477）/EV7（R478）/EV8（R479）先落库→**三度让号改取 R480**（先落库保号·后到让号）。
- 盘面陈旧基形态：battle-parity-ledger.md 与 tr-battle.md 盘面相对 HEAD 纯删除态（162/19 行·CMDBAR-APPLIER 姊妹窗在途陈旧盘面）＝**零触碰零代修**；本窗共享档增量一律自 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch·提交后核 R475-R478 节未被回退）。
- 本地班中前移实录：b4d3ca82→b2d4e7b4（RENDER-SKIRT5/R161）→14fc7162（CINEGATE-EV6/R477）→9e2db53f（RENDER-SKIRT6/R162）→21444997（CINEGATE-EV7/R478）→31c0dd11（RENDER-SKIRT7/R163）＝多窗并行热轮。
- 未跟踪件 `main`（盘面归属不明）＝零触碰（避雷清单③）。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0333.md（增补 MINIMAP-FLIP-EV 节·R480）；既档 join＝EV56②（R381 出生面/写方双形普查/裁定）/EV57①④（248 表 06 条目 SCROLL＋C7/寄存器形普查）/EV64/EV65（FUN_6f0a3c90 置位宿主与孤儿候选·本窗勘正候选翻转）/e0313 §D（走查体 410B 站级）/e0313:975·1051·1052（slot48/slot46/slot47 既档）/e0313:602（FUN_6f094dd0 习语助手既档）/e0333 A3（翻译公式）。
- 基准哈希：Game.dll sha256 e04d1716…0c3a 探针 S0 门实跑一致。
- 零桥工具：capstone 5（evidence/parsers/zero_disasm_func.py 体界规则＋自写单遍普查）；普查口径＝disp==0x0c 且基寄存器非 ESP/EBP（EV57④ 同口径）。

## 定谳摘要（详见 e0333 增补节）

1. **归属张力解**：FUN_6f0a3c20（CScrollFrame ctor）[0x6f0a3c20,0x6f0a3c99) 25 条＝尾双 or 站 0x6f0a3c8c（[esi+0x10],8）＋0x6f0a3c90（[esi+0xc],8）→0x6f0a3c90∈体界＝EV64/EV65「独立微体/静态孤儿」＝**体中点伪函数勘正候选**（内点站 caller 普查必然零命中）；EV65「置位方另找」改判撤销＝EV56「ctor 体内」原判维持。
2. **写方全编码形普查**（EV56 只查 83/81 的盲区补全，.text 3,879,863 条单遍）：80/66/xor/and 清/C6/66C7/imm≠8-or 全零；or8_dword 恰 {0x6f0a3c90}；mov8_dword 410 站帧带零；or_reg 89 站（EV56 记 102＝口径差登记不裁定）帧带恰 16＝**全为习语族传播形 `or [+0xc],([+0x10]|param)`**＝bit3 只经 [+0x10] 传播（仅 CScrollFrame 系带）。
3. **caller 三通道矩阵**：FUN_6f0a3ce0（11B 使能原语＋尾跳 0x6f0bd240）与 FUN_6f094dd0（习语助手既档）**双真静态孤儿**（E8/E9/dword 全零）；ctor E8 恰 3＝{0x6f08e9a6∈FUN_6f08e950 SCROLL wrapper（EV57① 复钉）/0x6f0acfe9∈FUN_6f0acdf0/0x6f0ae3e6∈FUN_6f0ae290 编辑框族}。
4. **语义终形（R469 沿留②闭合）**：bit3＝CScrollFrame 出生旗（ctor 尾双写·出生合成态 [+0xc]=0x1a 推导标注）＋习语幂等重申；非 CScrollFrame 帧静态不可达；祖先链（minimap→容器[+0x41c]→CGameUI）bit3 全零→走查翻转支不触发→M(+0x72c) 直收屏幕 UI 域（EV56 裁定维持·写方侧加固闭合）。
5. **走查翻译域既档 join 复钉＋新细节**：FUN_6f0996e0 [0x6f0996e0,0x6f09987a) bit3 门全支站级（e0313 §D join）；新细节＝bit3 置位帧自身永不成为 hit 目标（0x6f09983e/0x6f099844 门序）；slot48 getter FUN_6f0a3d00 [..,0x6f0a3d20) 32B＝[+0x168/+0x16c] 双值；slot10/slot48 纯 vt 承载（E8/E9 零·dword 唯一=vt 槽）；vt 复钉 slot46=0x6f0a20f0/slot47=0x6f0a1f80。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_minimap_flip_ev.py`：首跑 72/9（自身面）→二跑 80/3（手抄钉值三笔）→**三跑起 83 PASS / 0 FAIL**；`--write` 双跑＋`--check` 复跑同哈希 sha256 `59a607fa48f0eb0c0f8c4f3c87a390c2f8ee88de25bab7ae740f2e074957795f`（摘要 2076B 纯 LF）。机器读数为准，钉值按读数修正（or modrm 0x4E／走查门 disp32 形 7 字节／ret 4＝3 字节）。
- 全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。

## 未决项与沿留（R481 起）

①FUN_6f0acdf0 宿主身份②FUN_6f0ae290 编辑框族构造体全形（vt 0x6f95bcbc）③FUN_6f0a71b0 第二滚动族 ctor（vt 0x6f95af28）身份与域语义④FUN_6f09d2b0 bit6 使能臂域语义（E8 恰 24）⑤0x6f0a3cf0 尾跳 0x6f0bd240 连接体宿主链——均＝按需⑥R478/R477/R476/R475/R473/R472/R470 沿留原样。前身窗 sess_666a859b 的 needs_attention 待批卡＝调度侧待办（需用户处置）。

## 账目

docs/evidence/e0333.md（增补 MINIMAP-FLIP-EV 节·盘面 w/lf 直追加）＋battle 台账 R480 节（BLOBFILE）＋docs/tracks/tr-battle.md 前沿行 R480 置顶（BLOBFILE·动态锚 1:1 前插）＋探针/摘要两新件＋本任务记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝crates/ 零触碰＝他窗在途件零触碰零代修零卷入＝工作件留 .local/minimap-flip-ev/ 不入仓。


## 收班追续（2026-12-18·R514 对账核转勘正笔）

- 本窗在跑期间被调度侧判 needs_attention（runtime_command_138·实为在跑非死窗）＝接棒窗 sess_7d6652a0（MINIMAP-FLIP-EV2·a6bf3de3）消化本窗在途完成稿改号 **R482** 落库（探针/摘要/本任务记录/e0333 节全数入库·其 --check 复核 83 PASS）＝R469 沿留②闭合归属＝R482＝本窗零新落库零重证；R513（CMDBAR-APPLIER-EV）查库同面「引用即闭」双确认。
- 接棒窗沿留①②③④⑤（FUN_6f0acdf0/FUN_6f0ae290/FUN_6f0a71b0/FUN_6f09d2b0/0x6f0a3cf0）已由 R484/R486/R490 链窗连环消费；台账班中滚动 R476→R513。
- 遗留勘正＝台账 R482 节＋e0333 R482 节验证行引旧哈希 59a607fa（接棒窗 --check 时点观测·早于本窗 R480 模板改号重写）＝入库工件实为 ea317777（本窗 --check 83 PASS 终验复现·sha256 机械复核）＝勘正随 R514 落库（R482 原文不改·e0333 尾节勘正注记）。
- 自纠＝班中「e0333 缩水 132KB」判读为 decode 字符数 vs blob 字节数口径误读（bytes 链 441344→479422B 单调递增零丢失）＝既档坑族复证。
- 调度侧待办＝sess_666a859b（runtime_command_125）待批卡需用户处置（本窗会话卡态由调度侧自核）。
