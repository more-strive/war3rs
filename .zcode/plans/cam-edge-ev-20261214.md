# CAM-EDGE-EV 边缘滚动/对局光标域取证窗任务记录（2026-12-14，battle 台账 R335；LF）

## 目标（任务书四面）

主攻 A＝边缘滚动完整链定谳（E-0213 未决①二次收窄→目标闭合）；B＝对局光标 21 形状内层体级（E-0262 勘误③余项）；C＝CDragScroll 补面（中键支线备料）；D＝0x1a0068 dword 十站容器归属清账（E-0335 Q2）。纯取证零码。

## 开工对账

- git fetch 后 HEAD＝a1604ee8（R332 补录笔）；班中 HEAD 前移两笔＝29033fc1（WSIM-EV35 R333 落库）＋3f110ee0（OVL-FP-SWITCH-W R334 落库），逐笔账目零涉本窗触及件；台账末节现读 R334＝**顺延取号 R335 零撞号**（任务书无预取号）。
- 目标哈希 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 哨兵／工作树：触及五件开工时全 HEAD 干净；他窗在途件（INDEX-W28 lan 域 countdown.rs/runtime/lan.rs 两 M 件＋index-w28 计划、logo.png 非项目产物）零触碰零卷入。

## 查库先行（命中即引）

- E-0213（0x8026a 链/未决①④）／E-0254（事实F 激发带宿主+WRES-EV 增补 §2 六通道）／E-0262（46 站+勘误③）／E-0313（Q1/A5＝FUN_6f266020 昼夜判别体级 16 向量全绿＋Q2 FUN_6f2651d0 特效句柄）／E-0333（0x10065 minimap 拖拽+FUN_6f3a0250）／E-0335（Q1 模式族 vt/slot3 臂表+Q2 0x1a0068 十站分类）／e0340 增补十五（0x6f3a 带体级）/E-0250 增补十二③（0.03f 勘误候选三件）/E-0130（光标 IAT 槽表）/e0056（GetCursorPos 锚）/CAM-EV3 记忆（FUN_6f37be80 框选投影器/FUN_6f3431c0 旋转读点）。在库 dump：`_dump/e0260/0x6f398520.c`/`0x6f3681c0.c`；raw：e0213g/i/j/k（FUN_6f27d450/6f26b620/6f27d6e0/6f27cc30/6f27cf10/6f26de60/6f26b550）。

## REA job（共享桥热，driver 36660；四发 97 调用全正结论零 isError；零冷启动零切目标）

| job | 内容 |
|---|---|
| ev58-a-edge-resolve-stations（50 调） | open_binary＋46 站 resolve_containing_procedure＋FUN_6f3681c0/6f368160/6f27cc30/6f27cf10 procedure_info |
| ev58-b-edge-bodies（47 调） | FUN_6f363020/6f37a1d0/6f373650/6f39fcd0/6f3a4fa0/6f3a5da0 体级＋微写体 asm＋输入带宿主族＋FUN_6f023310 偏好分发 |
| ev58-c-edge-c-face-hosts（37 调） | FUN_6f3739e0/6f373ac0/6f770b30/6f656a90/6f651920/6f7670f0/6f88bbd0/6f88d020＋偏好 case 宿主＋FUN_6f666d50 asm＋CDragScrollMode vt read_bytes＋B 面分派族 |
| ev58-d-edge-tail（13 调） | 5 站 resolve（全 None＝未析 interior）＋CDragScrollMode slot7/9/10＋速度 setter 对＋FUN_6f346130/6f36c900/6f0b73b0 |

raw 按 spool started 原名入 `evidence/raw/`（out-20261214085257/090254→085410/085825/090204 系）；体档工作件留 `.local/cam-edge-ev/` 不入仓。

## 零桥探针

`evidence/parsers/probe_cam_edge_ev_static.py` v2 sha256 `5ef807dc4905e9ce4732d8f775931ad7f1cedfd6ed87a44ecc4f7430f9d99da0`；31/31 PASS（首跑 2 红全探针自身钉值约定：e0056 锚=call 操作码位 vs 本探针操作数位、WRES 四站=操作码位 vs 操作数位——「自检红先核自己钉值」先例）；`--write` 双跑同哈希 sha256 `79ba26eebae64762bc4ed6e64426a1ef1bb8ce74089e4cf529c88985703763a5`→`evidence/summaries/cam-edge-ev-20261214.txt`。S1 输入 IAT／S2 DAT_6fbede80 全站／S3 0x1a0068 十站／S4 0x80262..0x80272 事件键全表／S5 平移对象带／S6 E8 直调普查／S7 FUN_6f398520 字节／S8 微写体 caller／S9 速度因子+0x84=1 站。

## 定谳交付（登记面）

- **A 面→`docs/evidence/e0213.md` 增补**：①面③「激发带=边缘检测读点带」证伪＋未决①反向闭合（带内逐键全表＝昼夜/特效/定时器/观察者事件键）②E-0250 增补十二③勘误候选 (a)(b)(c) 采纳裁定③平移施加级全链站序④两平移核 caller 面全谱封闭（静态零边缘宿主负结论）⑤平移对象带未决④大半闭合（使能/拆解/复位/备用时长四原语体级+容器 vtable 0x6f975420）⑥光标屏幕 xy 源（WndProc FUN_6f153710→FUN_6f153650 链+GetCursorPos 7 站/SetCursorPos 5 站全表）⑦DAT_6fbede80 11 站宿主分型⑧鼠标缓存读者族归类（相机域零读者）⑨偏好面 case 表+速度因子 setter（[mgr+0x4fc/0x500]，v/100+0.5∈[0.5,1.5]）⑩边缘判定生产体七通道排除表+沿留⑪落码契约。
- **B 面→`docs/evidence/e0262.md` 增补**：FUN_6f363020 685B 体级全分派表（kind 0..0x15→六族）+双槽换装语义（+0x660/+0x664）+21 站 containment 定谳+FUN_6f398520 字节精化。
- **C/D 面→`docs/evidence/e0340.md` 增补二十六**：FUN_6f398520 别名精化+88 站全谱放宽、管理器域字段面、FUN_6f3739e0 启动体（0x6f373aa2 写站两通道裁定）、FUN_6f3747f0 反投影核+FUN_6f36c900 NDC、推进/停用对、slot3 分派恰四臂（e0335「第五臂」闭合）、c9 臂中键定谳、CDragScrollMode vt 11 槽全表、0x10065 查库引用、0x1a0068 十站容器归属全表（零悬站）。

## 未决项（沿留移交，R336 起）

1. **边缘判定生产体静态未定位**（七通道排除表在 e0213.md 增补⑩）：候选＝0x6f772xxx 未析簇零桥逐体／[0x6fbe4fd0]=1 运行期写方（他机）／FUN_6f366950 屏界换算面／mgr 速度因子读者域。
2. mgr+0x4fc 全 .text 零读站；+0x500 唯一读站 0x6f7a798e 归属；CGameUI ctor +0x24c/0x250/0x254 成员创建面。
3. FUN_6f3739e0 后两 caller（0x6f3a68c6/0x6f3a7078）容器；+0x88 读方；FUN_6f666d50 vt+0xe4 宿主类身份（E-0254 沿留变体）。
4. kind↔业务形状名语料对照；速度因子业务名语料对照；0x80266 键业务名；DAT_6fbede80 运行期写方（他机）。
5. 0x8026x 带勘误的产品侧对齐（camstate EVT_PAN_TICK/game_input 载荷注）归其域窗。

## 实现范围与验证结果

纯取证零码：零 crates/ 触碰；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。触及件＝docs/evidence/{e0213,e0262,e0340}.md＋evidence/{jobs×4,raw×4,parsers/probe_cam_edge_ev_static.py,summaries/cam-edge-ev-20261214.txt}＋.zcode/plans/{battle-parity-ledger.md（R335 节 BLOBFILE）,tr-battle 前沿行（BLOBFILE）,本记录}。验证＝探针 --write/--check 双跑同哈希全绿（31/31）＋纯文档零测试面＋**全量未跑（多窗口令 2026-12-05）**。共享档增量自 HEAD 3f110ee0 blob 构造（BLOBFILE），行尾按 `git ls-files --eol` 实判（e0213/e0340 w/lf 纯 LF 追加；e0262 w/crlf 盘面形 blob 纯 LF）。
