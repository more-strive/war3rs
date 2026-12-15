# LIST-ANCHOR-W4 续棒取证窗（任务记录·2026-12-15）

- **目标**（WATCHER 续棒令）：menu 台账 R398 沿留①②③清账（纯取证零码·零桥）＝①slot-71 行布流段逐句（首可见行算式/行窗滑动·E-0277④ 延伸）②[+0x1f0] 全部写站归属归类③slot-71 caller 链（SetData/脏标路径）。
- **开工对账**：HEAD 现读；台账末节 R398＝本窗初取 R399→**撞号让号**（MENU-SCROLL-W 回写接线窗 R399 先落库＝消费本窗 R398 证据完成 SUBSCREEN_SPECS 五屏锚回写＋slot-71 可见性门接线·R396「产品恒显 vs 原版内容适配隐藏」差异登记解除）＝本窗改取 **R400**。基准身份 certutil 实跑一致（`War3.exe` `487622df…5e0f2`／`Game.dll` `e04d1716…0c3a`）。
- **证据 ID 与查库**：E-0169（ctor 值站／slot-72 尾 [+0x210]=1 脏标／int→float 表 0x6951 7c0 同源／行帧数组 +0x224/+0x228）／E-0169 slot87（FUN_6f28be80 在档 join）／E-0277④（FUN_6f291b10 首可见行／slot71 行窗口布流身份）／E-0316②③（FUN_6f29ba20 装载体／FUN_6f2a1500 枚举重建／[+0x224] visible 读法）／E-0317④（行宽算式／CMapListBoxItem vt[68] +0x1f0 高亮底框）／E-0331 Q10(c)（[+0x1f4] 选中节点／[+0x1ec] 计数链）／E-0325 增补十一（域A +0xb0 位级名）／R394（slot-55 绑定尾 [+0x210]/[+0x214]=1 双旗钉）／R398（slot-71 滚动条门段／写站普查）。
- **取证经过（零桥）**：①slot-71 全形 219 条对齐重解（滚动条门段 R398 已钉跳过）→头段/行窗段/链哨兵/尾段四块逐站转录；②[+0x1f0] 写站普查扩展（C7/89/01/83/FF 全形）→inc 族/set 族/ROW 族三分→capstone 8 字节窗偶发空解坑＝Q2 节全改字节恒等钉（FF 86/83/87、89 86/87/be、83 be、C7 86 形）；③caller 普查初跑用错偏移（0x124=slot73）→自纠 0x11C 重跑＝31 站→两菜单带触发站上下文对读→FUN_6f297f70 脏标门发现→虚表归属扫描＝slot11→CMapList slot11 覆写 FUN_6f297fd0 追认→触发链全谱闭合。
- **定谳（沿留①）**：slot-71 布流段全形（脏标清零→矩形双门→首可见行→[+0x218] 门→滚动条 st0 返值宽度调整→行宽参＝w−2×内缩承 E-0317④→链哨兵有符号 jg 环→行四虚调（数据绑定/显/SetWidth/选中旗）→超额隐→脏通知→[+0x218] 清）。
- **定谳（沿留②）**：**+0x1f0 三重对象语义**＝LIST 条目总数（inc 8 站 5 函数＋set 7 站 7 函数＋cmp 读族三同胞）／ROW 高亮底框槽（ctor 族 4 站）／SB max（movss 形族）——跨类同名偏移读站按对象类别归类。
- **定谳（沿留③）**：触发链全谱＝E8/E9 直调 0＋call [reg+0x11C] 31 站＋菜单带两路（装载体直调 0x6f29baf0／**slot11 脏标消费门 FUN_6f297f70＝CListBoxWar3 slot11**：[+0x214]→vt[72]／[+0x210]→vt[71]）＋**CMapList slot11 覆写 FUN_6f297fd0**（[+0x23c] 重建旗→枚举重建→尾调基门）＝全图闭合。
- **探针与双跑验证**：`evidence/parsers/probe_list_anchor_w4_slot71chain.py` → `evidence/summaries/list-anchor-w4-slot71chain.txt`（sha256 `4880010f336933932a3e52a501f04222476b89e0c511bdeb1d227fd2a02cccb0`，**68/68 PASS**，--write/--check 双跑同哈希）。实现范围＝零 crates 行为码。
- **未决项（移交 R401 起）**：①slot11 泵侧调用链（slot-11 caller 面·帧更新泵域）②set 族七函数逐函数身份③[+0x214] 全部写站谱④World 域同槽站归属照录。
- **验证结果**：探针 68/68 PASS 双跑同哈希；纯取证零 crates（cargo 门不适用）；**全量未跑〔多窗口令〕**；零 REA job、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- **提交清单（本窗文件）**：`evidence/parsers/probe_list_anchor_w4_slot71chain.py`、`evidence/summaries/list-anchor-w4-slot71chain.txt`、`docs/evidence/e0169.md`（增补三·CRLF 保形）、`.zcode/plans/menu-parity-ledger.md`（R400 行·R399 他窗先落库让号）、本记录。探针工作件留 `.local/list-anchor-w4/` 不入仓。
