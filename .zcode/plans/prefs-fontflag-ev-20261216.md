# PREFS-FONTFLAG-EV 任务记录（2026-12-16）

## 目标
prefs 线纯取证窗（menu 台账 R421·E-0287 增补 P）：清账 R415 沿留⑤→R419 沿留③→R420 沿留④ 接转件两半——①字体旗 `0x200`／`8` 的位名（E-0224 旗标块域）与消费源字节面；②`[FontHeights] ChatroomHeaders` 语料数值（E-0334 增补 MENU-EV10 普查表含该键·数值未读）与消费面 join。零 REA job（零桥 capstone＋PE 直读＋MPQ 语料直读通道）；零 War3.exe 启动/attach、零运行期探针、零视觉判读。

## 证据 ID 与查库命中（引用不重证）
- **E-0111 事实③**：FontFlags 八名表 0x6f959c98 全 dump 在库＝位名直接命中（0x200=HIGHLIGHTONMOUSEOVER、0x8=FIXEDSIZE），本窗字节级复钉全 8 对＋strtok 分隔串 ' |'@0x6f956d8c。
- **E-0224**：旗标块域 rt+0x1f0→Ordinal_401 8B {flags,mask}；FUN_6f0a93e0 APPLY 序；旗标合成 FUN_6f0a9620 ×0x40 平移表（8→0x200）；FUN_6f17e9c0 引擎重映射（0x200→4）；引擎位 4 行高源（事实①）；slot66 FUN_6f0aa2d0 消费序与色三态挑支（增补节①）；+0x224 脏位；PASSWORDFIELD 0x100 不进位链先例。
- **e0287 增补 L 事实㊿**：势力标题帧写站族站表（c-flags 0x6f299c0d–c22 字节钉·读站 0x6f299b45–6f·0.003f 高加项 0x6f97b458）；增补 M/O 沿留接转记录。
- **E-0223 事实④**：FUN_6f02a2f0 读器体（偏好槽 0xd→存在判→直取→miss 双路→全 miss 返栈缺省）；节 "FontHeights" @0x6f97b4b8·[0x6fb68fb8] cell。
- **E-0334 增补 MENU-EV9 B 节／MENU-EV10**：UI\MiscUI.txt 四版本 sha/size、[FontHeights] 42 键全谱、15 核心键值、78 站普查（ChatroomHeaders 唯一直读站 0x6f299b8d）、33 键交集。
- **E-0321**：分组模式标题帧行为面（金色势力标题/悬停白/禁用灰）。
- **E-0130**：MPQ 覆盖序（War3Patch 生效档）。

## 资源/REA 依赖
- testdata\WarcraftIIIFrozenThrone\{War3.exe,Game.dll}（基准哈希双符实跑核过：487622df…5e0f2／e04d1716…0c3a）。
- testdata MPQ 四档：war3.mpq/War3x.mpq/War3xLocal.mpq/War3Patch.mpq（evidence/parsers/probe_e0130_mpq_effective.py Arch＋probe_e0167_fdf_panels.py Archive＋probe_e0334_menu_text_fonts_emu.py read_any＋menu-ev10 parse_font_heights 复用通道）。
- REA 桥本窗未探未投（纯零桥字节面＋语料直读即闭合，无空洞需要 job）。

## 定谳（详见 e0287.md 增补 P）
1. **位名闭合**：0x200=HIGHLIGHTONMOUSEOVER（八名表[4]）、0x8=FIXEDSIZE（八名表[0]）。写站族＝FUN_6f2998f0 势力标题帧 0x6f299c0d–c22 push 0x200/push 8→FUN_6f0a93e0×2（靶实解）；置旗原语体头 48B 新钉＝块[0] flags|=(mask|old|arg)（E-0224「|= 入参|块[1]」字节级坐实）＋delta≠0 call FUN_6f0a9e70＋[esi+0x224]=1 置脏。
2. **消费源字节面（新钉）**：FUN_6f0a9490 体 0x1A=26B＝[帧+0x1f0]->flags 解引位测试（and [ebp+8]／cmp 同值／sete 全位满足）＝测试源原始旗标块非合成值；slot66 体窗普查 push+call→FUN_6f0a9490 恰 2 站 {0x80@0x6f0aa356, 0x200@0x6f0aa37c} 无 0x100；0x200 站尾 test/je +0xd/push 0x10＝旗标真才进态门组→高亮色 [帧+0x1f8]（0xffffffff 白）否则主色 0xfffed312 金＝势力标题悬停变白。
3. **FIXEDSIZE 链（在库 join）**：0x8→×0x40→合成 0x200→FUN_6f17e9c0→引擎位 4 行高源（帧高 vs 面像素高）；0x200 不入平移表＝唯 slot66 色挑支消费。
4. **ChatroomHeaders=0.011 三版本同值**（新证·全库 grep 数值与注释此前零命中）；原行注释 "team headers in the pre-game chatroom"（原版自带业务名·本窗首录）；War3Patch 生效→生效值 0.011。
5. **消费面 join**：唯一直读站 0x6f299b8d∈FUN_6f2998f0→FUN_6f02a2f0('FontHeights','ChatroomHeaders',0.0)→fadd +0.003f（0x3b449ba6@0x6f97b458）→SetHeight 写布局 [+0x5c]＝生效标题高 0.011+0.003=0.014（UI 域）。

## 未决项（沿留移交 R422 起）
- [核+0x3f0]/[+0x3f4] 填充写方（Ordinal_402 外部模块通道/运行期他机裁决）。
- GS 带 +0x18 flag 域名与 +0x29 容量 byte 写方。
- GS 方法集 18 函数逐体业务名（按需）；e0109② 勘误候选⑥裁定归其窗；[GS+0x2c] 恒 0 运行期裁决。
- FUN_6f280690 11603B 逐支（E-0266 未决②）；FUN_6f30e020/6f30c590 细面（字体旗/ChatroomHeaders 两件本窗销案）。
- R411 照录四件；R418 两件；[记录+0x28c] 旗细名（会话管理器域他窗）。
- 新增候选：FUN_6f0a9e70（旗 delta 通知体）体级未逐（归 E-0224 域窗按需）。

## 实现范围
纯取证零码：crates/ 零触碰。产出＝探针 evidence/parsers/probe_prefs_fontflag_ev.py（新件）＋摘要 evidence/summaries/prefs-fontflag-ev.txt（新件 41 行纯 LF）＋docs/evidence/e0287.md 增补 P（BLOBFILE 自 cb7dd144 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/menu-parity-ledger.md R421 节（BLOBFILE 同口径）＋docs/tracks/tr-prefs.md 前沿行 R421 1:1 替换（BLOBFILE 同口径）＋本任务记录（新件 LF）。工作件留 .local/prefs-fontflag-ev/ 不入仓；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入。

## 验证结果（实际输出）
- 探针：`python -I evidence/parsers/probe_prefs_fontflag_ev.py` → **29 PASS / 0 FAIL**；`--write` → `written: evidence/summaries/prefs-fontflag-ev.txt`；`--check` → `check same = True`（rc=0）；摘要 sha256 `7190407a725eb367bf3f8a2e2289c84fe77a3f39f33c10253a0094bffe25cccb`（41 行纯 LF·CR=0）。
- 自检红两轮 5 笔全自身钉值缺陷（0x1000/0x2000 小端序误写两笔＋slot66 站/置旗体/读站三处读长切短）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑（索引 token 零触碰）；**全量未跑（多窗口令）**。
- blob 构造核验：三 blob CR=0、尾 LF、基点=cb7dd144 HEAD blob 字节（e0287 173719→181197B／台账 1378509→1383815B／tr-prefs 4501→4414B·L10 2934→2847B）。
