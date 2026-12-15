# OCCUP-ORDER-EV 载货订单带中段三虚槽与占用进度数值源取证窗（render 台账 w44 第 109 轮·2026-12-15）

> 纯取证零码；零 REA job〔`rea-job.mjs --status`＝驱动未运行·Ghidra 桥冷＝全程零桥 PE 直读＋capstone 5.0.7〕；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台；零 cargo 面。

## 目标

消费 render 台账 R106 追记沿留②③与 e0264 增补八沿留②（E-0264 域，`docs/evidence/e0264.md` 增补八、九）：

- ② 订单带体 `FUN_6f56feb0`（734B，ret 0xc）中段三虚槽 vt+0x348／vt+0x3cc／vt+0x3d0 的语义（'Adro' 能力域）。
- ③ `FUN_6f043700` 键 0xd01c1 的消费方。
- ④ 增补八沿留②：slot28 实现体 `FUN_6f3abb40` 六重门与子管理器 vt+0x18／vt+0x1c 的业务语义、占用进度数值源，与增补七 `occup_update_ops` 逐项对合。

R106 沿留①（+0xb4 副基类名）已由 R107、R108 追记闭合（CTextArea），不重取。

## 开工对账（2026-12-15）

- `git fetch` 后 HEAD `a0d6616d` = origin/main；盘面 M 13 件与任务书避雷清单一致（他窗在途/陈旧基，零触碰）。
- 近 36h `git log` 触及本面仅 38e4664c（R106）/4f7b148c/5453e7e6（R103）；无 OCCUP-ORDER 窗落库。
- render 台账 HEAD blob 末节＝「w44 第103轮」＋追记行 R373/R103续轮/R105/R106/R107/R108/R386/R388；R107＝+0xb4 副基类名＝CTextArea、R108＝双 COL 形态＋`0x6f0bce10` 取矩形体——两追记闭的是 R106 沿留①，②③④无人在库闭 ⇒ 按原任务面开做，本窗开新节认领第 109 轮（R104–R108 号已被追记占用）。
- 班中他窗续落四笔（6c842224 prefs／d4d96d55 menu／33eb2053 audio／1e776f1c battle），与本窗三份共享档零交集；落库基点以提交一刻 HEAD 现读、`--base` 显式绑定。
- 基准哈希 `sha256sum` 实跑：War3.exe `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`、Game.dll `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`，均与公共纪律基准一致。
- 查库先行命中（引用不重证）：E-0231（`FUN_6f037ca0` 订阅句柄获取底座全形／CAgentTimer vt 0x6f95254c RTTI 定位与节点 +4 due·+8 timeout·+0xc 时间源）、E-0213 ③（fire 链 `FUN_6f035100`→`FUN_6f0370f0`→CAgentTimer slot3 造事件 {+8=key,+0x10=timer}）、E-0259 事实④（IsUnitHidden／IsUnitVisible native）、E-0336（一）／E-0257（CUnit vt+0x13c＝`0x6f671fc0` 死亡位取值器）、e0140:30／e0223:30（CLayoutFrame 槽 6/7 宽/高尺度积）、E-0309／E-0256／E-0278／E-0310／E-0336（键 0xd01c1 多域互证＝计时到期事件码）、e0264 增补五 A2/A3 与增补七 D3／消费注记九、R373/R374/R375。

## 证据 ID

- 登记：`docs/evidence/e0264.md` 增补十（E-0264 既有条目增补，零新 E-ID；EVIDENCE.md 索引 token 归收班窗零触碰）。
- 探针：`evidence/parsers/probe_occup_order_ev_cargo.py`（sha256 `7f7543538ce1019922d0ff232cbc676ecd471fa4bd8a4d811d8ee99530bbd14a`）；摘要：`evidence/summaries/occup-order-ev-cargo.txt`（sha256 `8d91f55ce837ee367dd54f764b281fe57114e3259f4a0dc82e6a1fa1b1a1fbc1`，2643 行）。
- 零 REA job／零 raw：全程零桥（PE 直读＋capstone），函数边界以 CC 填充或 ret 紧邻为准。

## 资源/REA 依赖

- 目标 `testdata\WarcraftIIIFrozenThrone\Game.dll`（哈希见上，探针首检）；War3.exe 仅核哈希不触碰内容。
- REA 共享桥未用；`--status` 探测照常在 spool 留一个 status 文件（驱动未运行时的既有行为，未动队列）。

## 取证结论

### ② 'Adro' 类与订单带三虚槽

- **'Adro'＝CAbilityCargoDrop**：全像 'Adro' 常量 0x4164726f 恰 5 站全在 .text，ASCII "Adro" 零命中；有 .rdata 虚表引用者唯一＝`FUN_6f57e580`（`mov eax,0x4164726f; ret`）＝vt 0x6fa1365c+0x1c 码 getter 槽→COL 0x6fab07bc→`.?AVCAbilityCargoDrop@@`（基链 CargoDrop→SimpleSpell→Spell→Button→CPower→Interfaced→CAbility，267 槽）。R106 所记 `FUN_6f57b390` 是同字节的 E8 共享查键助手（22 callers）。
- **vt+0x348＝订单 id getter**：CAbilitySpell 引入（CAbility 基类 189 槽无此槽）；基体 `0x6f418180`＝`mov eax,[ecx]; jmp [eax+0x308]`；CargoDrop slot194＝`0x6f589260`＝`mov eax,0xd0050; ret`。判据＝订单带把返回值与宿主当前订单对象 `[+0x24]` 对合，且各族常量体都返 0xd00xx。
- **vt+0x3cc／vt+0x3d0＝目标点 out-float getter**：SimpleSpell `0x6f418230`/`0x6f418270`＝`*arg=[this+0xf8]`/`[this+0x100]`；Spell 基类 `0x6f418250`/`0x6f418290`＝全局 0.0f。CAbility 族 493 类普查：(3cc,3d0) 全像仅两对值（220 类 SimpleSpell 派生／52 类 Spell 非 SimpleSpell 派生）。
- **订单带中段**：`edx=1`⇔宿主 `[host+0x19c]` 句柄对可解析且订单对象 `[+0x24]`==`Adro->vt+0x348()`（宿主当前订单即 'Adro' 单）；落点＝`arg2==0 ∧ Adro≠0 ∧ edx ∧ !(槽旗&4)` 时取 `Adro->vt+0x3cc()`/`0x3d0()`（卸在 Adro 目标点），否则 `host->vt+0xb8(&out)`（CUnit `0x6f668da0` 返 `&unit+0x164`）＋`FUN_6f03b720` 位置对（卸在宿主自身位置；x/y 角色按同位对合）。

### ③ 键 0xd01c1 消费链

- 布防站 `FUN_6f56fba0`：`FUN_6f043700(cargo+0x28c, &delay, 0xd01c1, cargo, 0, 0)`，delay＝数据字段 `FUN_6f3f78b0(cargo,[cargo+0x50])`；`cargo+0x28c`＝CAgentTimer（vt 0x6f95254c，ctor `FUN_6f48a960` 站 0x6f48aafb）。
- `FUN_6f043700`（217B/76 条，ret 0x14，350 E8 callers）＝布防包装：obj≠0 经订阅句柄底座 `FUN_6f037ca0`，obj＝0 复用节点 `[+8]`；再 `node->vt+8`。
- `CAgentTimer::Start`（`0x6f042fc0`，267B/99 条）：撤旧→把自身 arg2 槽改写为键→`FUN_6f043670` 取建管理器节点（**+0x1c＝键**、+4＝due、+8＝timeout、+0xc＝时钟源、+0x10＝0x20000、+0x14＝seq、+0x18＝属主）。**键不被任何表按值取用，是 node+0x1c 里的标签。**
- 到期：slot3 `0x6f043ad0`（154B/51 条）把 `[evt+0x1c]` 抄进静态 CAgentTimerEvent 0x6fb59820{+8 id，+0x10 timer}，再 `target->vt+0xc(target,&静态事件)`。
- 货运接收端 `FUN_6f587460`（127B/43 条，五货运类共享 slot3）链式减法分派：0xd01a0→vt+0x30c；0xd004f→`FUN_6f589550`；0xd0144→返 1；0xd01a2→vt+0x310；**0xd01c1→vt+0x314（slot197 `FUN_6f57e100` tick）**。货运 vt+0x32c＝`0x6f4c6500` 空 `ret 4`——货运族在 slot197 消费计时 id，不在 SellItem/Harvest 的 0x32c 槽。
- tick 体：`[+0x20]&0x200` 卸货旗→`FUN_6f56fba0(this,0,0)` 续卸＋重布防；否则 `FUN_6f567f40` 起卸。

### ④ slot28 六重门、COccupGrid 与占用进度数值源

- 子管理器＝**COccupGrid**（vt 0x6f992f68，基链 COccupGrid→CSimpleFrame→CLayoutFrame，ctor `FUN_6f3831a0`）；**vt+0x18／vt+0x1c＝CLayoutFrame 槽 6/7**＝`0x6f0bce40`（缩放×宽）／`0x6f0bcdf0`（缩放×高），slot28 把网格屏上宽高经 `FUN_6f0bd960`/`FUN_6f0bd7c0` 抄给 COccupUI 自身。
- **占用进度数值源＝'Acar' 实例 `[+0x74]`（已占空间）**：ctor 0x6f48a9a8 清零；装载 `FUN_6f582330` 站 0x6f5824f8 `+= FUN_6f46fbf0(cargo,1)`；卸货 0x6f570063／0x6f57dc65／0x6f57dda2 `−=`；读站 slot28 0x6f3abbc2 与 slot16 0x6f589a20。
- 与增补七 occup_update_ops 逐项对合（`FUN_6f3b1d80` 105B/37 条）：`n>[+0x134]`→增容门 ✓；`n≠[+0x138]`→全格回 0x40808080（`FUN_6f38f5d0`，增补七未记）＋记账门 ✓；逐活格置 0xFFFFF010 ✓。增容体 `FUN_6f3b1630` 常量族与绑定体 `FUN_6f3b37f0`（码＝'Advc' 即拒绑）全转录。
- 六重门：g1 `FUN_6f635190`==0（`word[unit+0x2e]&0x8000 ∧ FUN_6f30e9a0() ∧ ![game->[+0x34]+0x24]&1` 为隐藏支）；g2 CUnit vt+0x13c==0（死亡位）；g3 `byte[unit+0x20]&1`==0（IsUnitHidden）；g4 CUnit vt+0x100(0,4)≠0（本地玩家可见性 `0x6f6515f0`）；g5 `FUN_6f3597c0`≠0（CGameUI 且 `[+0x1ac]`/`[+0x1b0]` 非零）；g6 `FUN_6f358cf0`≠0（3D→2D）。

### 勘误候选（登记不翻原文，归 e0264 归属窗裁定）

1. 增补八 C「五货运能力 slot15（vt+0x3c）共享体 `FUN_6f5899f0`」→实为 slot16（vt+0x40）；slot15＝流装载体 `FUN_6f582020`。来源＝R103 探针写死元组（槽址 0x6f9b55c0，标注 0x3c）而槽址−表基＝0x40。
2. 增补八续轮①／增补九 A「`FUN_6f57dac0`＝slot194（vt+0x308）」→实为 slot195（vt+0x30c）；slot194＝`0x6f4bea70`。

## 未决项（沿留移交，第 110 轮起）

1. 订单 id 0xd0050／0xd004f 的名字未解析（串池 0x6f9acac0 无文件内指针表；本机语料无 common.j）。
2. `CAgentTimer::Start` 时基归一（池 `[+0x40]/[+0x44]`、`[+0x48]`、`FUN_6f0528b0`/`FUN_6f0529d0`）与 `FUN_6f032650` 入队体已转录未命名。
3. g1 两旗业务名（`word[unit+0x2e]` bit 0x8000／`[game->[+0x34]+0x24]` bit0）归运行期域。
4. `[cargo+0x50]` 数据字段号与 `[Adro+0xf8]/[+0x100]` 写方未追。
5. 宿主 `vt+0xb8`→`FUN_6f03b720` 位置惯用对仅读到位置拷贝。
6. slot28 钳制尾段数学与 CTextArea 取矩形（R107/R108 在档）的产品承载归消费窗。

## 实现范围

- 零行为代码、零 `crates/` 触碰。登记面：`docs/evidence/e0264.md` 增补十＋render 台账第 109 轮节＋`docs/tracks/tr-render.md` 前沿行置顶（三份共享档均 BLOBFILE 自落位前一刻 HEAD blob、纯 LF、显式 `--base`）＋本任务记录＋探针/摘要。EVIDENCE.md、TRACKS.md、`e0223.md` 零触碰；他窗在途件零触碰零代修零卷入。
- 归属裁定沿 R106：COccupUI 触发链上游归 render 台账承载；CAbility 货运族与 CAgentTimer 计时域属对局线能力/计时域，不迁台账。

## 验证结果

纯取证零码刀，聚焦口径＝探针三跑；**全量未跑（多窗口令）**，零 cargo 面。

```
python -I evidence/parsers/probe_occup_order_ev_cargo.py --write   → PASS 489 FAIL 0
sha256sum evidence/summaries/occup-order-ev-cargo.txt
  8d91f55ce837ee367dd54f764b281fe57114e3259f4a0dc82e6a1fa1b1a1fbc1
python -I evidence/parsers/probe_occup_order_ev_cargo.py --write   → PASS 489 FAIL 0
sha256sum evidence/summaries/occup-order-ev-cargo.txt
  8d91f55ce837ee367dd54f764b281fe57114e3259f4a0dc82e6a1fa1b1a1fbc1
python -I evidence/parsers/probe_occup_order_ev_cargo.py --check   → CHECK SAME-HASH / PASS 489 FAIL 0（exit 0）
```

探针构成：424 站级钉值（逐站 `地址→助记符 操作数`）＋65 结构断言（类身份/槽值/族普查/引用计数/体界/E8 caller 表）。首跑 8 红全为探针自身钉值缺陷（站址偏移 4 处、订单带条数口径含不含尾 int3、邻接式多加 4、族普查断言漏后段组），逐项对照反汇编修正后全绿，取证面零出入。

过程教训（非用户原话）：①修探针钉值时用了一次 `python -I - <<'PYEOF'` heredoc 打补丁，`\\xcc` 被 Git Bash 吞成字面 'Ì' 致语法错——含反斜杠转义的改写一律走 Write/Edit 工具（既有记忆 `win-gitbash-heredoc-backslash-halving` 再证）。②`struct.unpack` 不带偏移参数，读 PE 内 float 用 `unpack_from`。③R103/R106 的体条数口径含尾 int3、本探针 body 口径不含——同体两窗口读数差 1 属口径差，入档时注明。
