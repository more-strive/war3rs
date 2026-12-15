# PAGEBIND-FIRE-EV TeamSetup 行帧事件 fire 链与槽55 接收对象取证窗 任务记录（menu 台账 R415）

- **目标**：消费 tr-prefs 前沿行 R414 沿留移交前两件＋余力第三件（纯取证零码窗）：①事件 +0x14（case0xb 查表匹配值＝事件源帧）fire 链填充站＋条目 +0 行号字段读方＋条目下标与队号对合；②TeamSetup 槽55 FUN_6f29a860 vt+8 十对接收对象语义（E-0102 未决③）；③序段门 FUN_6f286b80/FUN_6f282af0/FUN_6f282140 三体业务名。第④件（数据核 [+0x3f4] 两判）与第⑤件（字体旗位名）留下一刀未取。
- **证据 ID**：新增＝E-0287 增补 M（事实 M1–M8）；消费/引用＝E-0101①②③、E-0102④⑤⑦（未决③本窗收口）、E-0094①⑥＋未决⑤收口注记、E-0244⑥、E-0109①④⑥⑦⑧、E-0273 D 节、E-0277②⑧⑨、e0321 消费注记六（R397）、E-0338 S6、e0287 增补 E/F/G/H/K/L。
- **资源/REA 依赖**：零 REA job（桥冷＝零桥 capstone 通道·evidence/parsers/zero_disasm_func.py 家族）；基准 Game.dll sha256 e04d1716…0c3a（testdata/WarcraftIIIFrozenThrone/，探针内断言）。
- **定谳摘要**（详见 e0287.md 增补 M）：
  - M1：event+0x14 填充站＝FUN_6f0be3a0 站 0x6f0be3be `mov [0x6fb66438],esi`（静态事件件组 0x6fb66424：+8 键 0x40090064/+0x10 钮/+0x14 源控件）。
  - M2：fire 三层＝slot4 FUN_6f0991f0（[event+0xC]=this 宿主桥）→FUN_6f0562e0 转发→slot5 FUN_6f056300 守卫（[this+8] 惰建注册表）→FUN_6f056340 桶走查（键比较用 arg1 稳定副本；载荷覆写 event+8→观察者槽3；全量派发不 consume-break）。FUN_6f056af0＝观察者注册原语（CControl/GS/TGS slot2 同体）。
  - M3：条目 +0 行号字段＝写后零读方（表族五宿主全只读条目+4；负结论双证＝disp32-0x180 全域普查 15 站＋姊妹域归置）。
  - M4：对合＝外层 team 值 0..0xc 枚举；条目下标=team 值；观察者条目下标=势力数（[GS+0x40] 经 FUN_6f29c890 写 [row+0x168]）→FUN_6f28ccb0 cmove 哨兵→引擎 0xc；显示刷新取现值不乐观改。
  - M5：槽55 委托十对＝CTeamSetup 以观察者身份在 CNetGlueGameSetup（GS slot2=0x6f056af0）订阅 NetGlue 事件码 {0,1,2,8,9,0xa,0xb,0xc,0xd,4}，载荷=本屏槽3 case 号（E-0102 未决③收口）。
  - M6：TeamSetup 槽3 跳表 12 项＋十一臂 wrapper 体级；row setter 标签精化＝FUN_6f29c260 颜色（+0x18c→ColorButtonValue +0x1b8）/FUN_6f29c5d0 下载进度（+0x198→DownloadValue +0x19c·0xff/0xfe/<100）/FUN_6f29d1c0 队号（+0x190→TeamButtonTitle +0x1b0）；case0xa=空臂返 1。
  - M7：序段门三体＝FUN_6f286b80=[GS+0x2c] 本地玩家记录序号 getter（写方未逐沿留）；FUN_6f282af0=[GS+0xac] 地图下载完成旗（写站 0x6f284217∈FUN_6f284140）；FUN_6f282140=玩家记录装载体（数据核+0x348 rep movsd 0x29·核缺席回退 FUN_6f30f560→FUN_6f30da70→FUN_6f283400）。
  - M8：网络槽门 FUN_6f30e890 体级（'NONE'→1／记录 +0x278>=3→0／否则 +0x28c 旗）；序段组合＝过门（在线）跳过下载旗直装记录、不过门（本地）须下载完成旗。
- **未决项（沿留移交 R416 起）**：①GS+0x2c 写方＋[GS+0xc]==4 态门＋[GS+0xb0] 域语义；②数据核 [+0x3f4] 两判业务名（R414 沿留④接转·本窗站址复钉 0x6f299a87/0x6f299e5d）；③字体旗 0x200/8 位名＋ChatroomHeaders 语料数值（R414 沿留⑤接转）；④FUN_6f280690 逐支（E-0266 未决②）＋R411 沿留①–⑤照录；⑤FUN_6f30e020/6f30c590 标识原语细面；⑥NONE 名→网络支（返 1）极性业务语义。
- **实现范围**：纯取证零码；crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）。本窗改动＝docs/evidence/e0287.md（增补 M）、docs/evidence/e0102.md（未决③收口注记）、.zcode/plans/menu-parity-ledger.md（R415 节）、docs/tracks/tr-prefs.md（前沿行 1:1 替换）、evidence/parsers/probe_pagebind_fire_ev.py、evidence/summaries/pagebind-fire-ev.txt、本记录。
- **验证结果**（实际输出）：`python -I evidence/parsers/probe_pagebind_fire_ev.py --write` → `PASS 36 FAIL 0`（首跑 31/4，四红全自身钉值/检查写法缺陷：GS 槽址错一槽／capstone 小立即数十进制漏 parse／FUN_6f296df0·FUN_6f28d070 前缘无 CC 填充 find_start 误归／断言写法残，修正后绿）；`--check` 复跑 → `CHECK PASS sha256 a22a16c3a1d76e3f1958831c3340397430b7a439478cad0c02a147ad8ecd9a2d`；摘要 55 行入 evidence/summaries/pagebind-fire-ev.txt。全量未跑（多窗口令·纯取证零 crates，cargo 门不适用）。
- **班中对账**：开工 HEAD=2ba66a1b＝任务书基点同点；git log 近 36h PAGEBIND-FIRE/6f286b80/6f282140 零命中＝任务面未被消费。班中他窗落库两笔＝dc8c18bf＋7b33c0a4（CTARGET-NAMES-EV R395/R396·battle 台账＋e0213＋tr-battle，与本窗四共享档零交集·避雷清单内）。menu 台账盘面为陈旧基（BLOBFILE 已落库节未回写工作树＝24 行 deletions 形态），本窗 R415 节自 HEAD blob 重造未读盘面。
