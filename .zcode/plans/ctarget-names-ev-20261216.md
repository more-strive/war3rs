# 任务记录：CTARGET-NAMES-EV CTargetMode kind 码与光标域取证窗（battle 台账 R395）

- **日期/窗口**：2026-12-16，ZCode 派工体系窗（模型 GLM-5.3-Flash），battle 线纯取证零码刀。
- **目标**：消费 battle 台账 R394 节沿留移交（R395 起）四件＝①kind 码 {2,4,6,0x100} 与返码 {0xdd,0x57} 业务名②事件/光标信息对象字段业务名④光标 id {4,5,6,7} 资产对照⑤二级 callee 六体（FUN_6f6a0180/6f2765e0/6f1c02d0/6f353620/6f1c5010/6f38b940）零桥站级转录；③（键码/配置键 id·运行期）⑥（能力链余项）⑦（R393 ③④⑤⑥⑦）留下一刀不取。

## 开工对账
- git fetch 后 HEAD＝2ba66a1b（=调度基点=origin/main 同点）；36h git log 按 CTARGET-NAMES/6f6a0180/6f2765e0 扫描零命中＝任务面未被消费；台账末节现读 R394＝取号 R395 零撞号。
- 基准哈希实跑双符：Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a／War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2（certutil 安全形态）。
- 盘面 git status --porcelain＝14 件 M（四台账＋e0109/e0134/e0169/e0223/e0317/e0321/e0333＋tr-audio/tr-battle/tr-storm）＝他窗在途/陈旧基，零触碰；本窗要动的 battle 台账与 tr-battle.md 按 BLOBFILE 自 HEAD blob 重造。
- 前棒 sess_6c4a5d5a（SLOT3-ARMS-EV R394 已落库 2ba66a1b）已收班，未联系。

## 证据 ID（查库先行命中即引）
E-0210（70 命令码表：0xa0010..0xa0015 UnitOrder 族名源）／E-0250:38,113,123,148,200（返码三态 0xdd=未识别订单）／E-0310:348（attack=0xd000f、attackground=0xd0010 勘误行）／E-0313 R195 INPUT-FHDRV-EV2 增补（四事件类 RTTI CGhostSpriteClickEvent/CSpriteTrackEvent/CGhostSpriteTrackEvent/CTrackableTrackEvent＋hover 事件序 [ev+0x34]）／e0262 R346 CAM-EDGE-EV3 增补（光标 token 注册表 id 表＋FUN_6f36d1a0 着色 RGB 表）／E-0130③（光标资产轴 UI\Cursor\* 9 名＋war3skins 皮肤轴口径）／e0333i（HUD-EV8 selector 分派 {2→cls0,4/6→cls1,0x100→cls2}＋0xdd→cls0 重试＋FUN_6f359d40/6f358930 计数包裹）／E-0259（FUN_6f1c3010 迷雾态机 ECX=CFogOfWarMap）／e0309（FUN_6f6806d0=IssueInstantPointOrderById 内层点单原语）／e0134（FUN_6f363830 交互带可行走覆载查询包装体）／e0318（FUN_6f364120 UnitAddIndicator 同形）／ui-audio-render-tail-static（FUN_6f6735c0=AutoCastButtonClick）＋R394/R393 探针与摘要在库件。

## 资源/REA 依赖
零 REA job（桥冷＝零桥 capstone 递归下降通道，复用 .local/slot3-arms-ev/ 的 rdis.py/disauto.py 工作件）；Game.dll 真字节直读（testdata\WarcraftIIIFrozenThrone\）；无 MPQ/外部资源新解析（光标资产轴沿 E-0130 在库口径，本机不做语料装载）。

## 实现范围（定谳）
1. **①kind 码业务名链（字节级）**：分派族五体尾 call 发送体，发送体 CNetCommand 码 imm32 机械提取（名源 E-0210）＝kind 2→FUN_6f3ae540→FUN_6f69fcd0（0xa0011 UnitOrderTargetPoint）／kind 6→FUN_6f3ae660→FUN_6f69feb0（0xa0012 UnitOrderTargetImage＋体含第二记录 0xa0010 UnitOrderBasic @0x6f69ffcf）／kind 4·6→FUN_6f3ae6f0→FUN_6f6a0180（0xa0014 UnitOrderTargetImageFogged）／kind 0x100→FUN_6f3ae5d0→FUN_6f69fda0（0xa0013 UnitOrderTargetImage2）＋FUN_6f3ae780→FUN_6f6a02b0（0xa0015 Fogged2）。kind 2=点目标／4·6=图像目标（4 近距 'CloseEnoughRange' 变体·e0340 在档）／0x100=图像目标 2。
2. **①返码业务名**：0xdd=未识别订单（E-0250）＋补钉 FUN_6f2765e0 空选集 `mov edi,0xdd` 站 0x6f27660f＋显示路径 FUN_6f353620(0xdd) 出表→NULL 无文本；回落语境 e0333i 0xdd→cls0 重试／R394 ⑦ kind6∧0xdd→case0。0x57→串键 "Cantpawn"@0x6f98d024（无音效支）。
3. **⑤六体体级**：FUN_6f6a0180（294B）=UI 直发 CNetCommandUnitOrderTargetImageFogged 装配发送体（栈记录 vt 0x6f986dac/码 0xa0014/子码 0x14/源字段拷贝/[0x6fbb81d4] 缺省→FUN_6f1c3330→FUN_6f2735e0→FUN_6f69a4d0）；FUN_6f2765e0（164B）=选集逐员订单尝试聚合体（空选集 0xdd/FUN_6f359d40 包裹/逐员 FUN_6f6806d0/0 受理即出/最小返码/FUN_6f358930 包裹）；FUN_6f1c02d0（124B）=迷雾位掩码查询体（[this+0x34]=CFogOfWarMap/+0x60,+0x68,+0x6c 几何/表 A 0xfff+表 B 0xf000→FUN_6f1c3010/(值&mask)!=0；壳 FUN_6f1bfcb0 45B）；FUN_6f1c5010（33B）=虚槽委托薄包装（[[arg2]+0xec]→FUN_6f1c4fe0）；FUN_6f353620（2229B＋217 项跳表）=命令错误码→串键全表（200 键＋17 缺省 NULL；出表码 NULL）；FUN_6f38b940（230B）=右键分派带（ecx=订单 id 非-thiscall/{0xd000f,0xd0010} 种族字母门/FUN_6f6737c0→FUN_6f6735c0 AutoCastButtonClick→FUN_6f673640）。
4. **②事件/光标对象字段**：四事件类 RTTI（E-0313 join）＋四 ctor 最小构造字节钉；+0x28 以后发送方填＝track 事件（FUN_6f36ec40）：+0x1c..+0x23 拾取位置 qword/+0x24 拾取上下文/+0x2c 旧悬停实体句柄/+0x30 新悬停实体句柄/+0x34 入场旗（0=离场/1=入场）/wf slot4 发送；click 事件（slot14）：+0x34·+0x38 幽灵图句柄对（'+wgh' CGhostImage·+0x38 站 0x6f367f8e）。
5. **④光标 id 资产对照**：功能轴 e0262 R346 字节重证（4=InvalidTarget/5=HoldItem/6=Scroll/7=Left·11 串逐址断言）；着色轴 RGB 表 id4=ffffff/id5=ffff00/id6=ff0000/id7=00ff00；资产轴 E-0130③ 口径（UI\Cursor\* 9 名·皮肤轴 war3skins 五节）＝功能 id↔贴图一一对应静态面不存在＝同模型按 id 着色/序列区分。

## 勘正候选（登记不翻原文）
(a) R394「FUN_6f38b940(this,[mode+0x10],…)」首参读法＝真字节 ecx=[mode+0x10] 订单 id、edx=[ebp-0x8] 对象（vt 对比较=订单 id 对常量池非类 vtable）；(b) R394 摘要「case 207 项」＝真字节 217 项（200 键＋17 NULL）；(c) e0250:1688 分派族表缺第五形（R394 已登记）。

## 未决项（沿留移交 R396 起）
①FUN_6f6737c0／FUN_6f673640 两体业务名②FUN_6f69feb0 双记录臂（0xa0012/0xa0010）分派条件③CGhostImage（'+wgh'）字段业务名全表（类布局专项）④FUN_6f2735e0 体级与 [0x6fbb81d4] 缺省值语义⑤R394 沿留③键码/配置键 id 键名（运行期）⑥能力链余项照录⑦R393 ③④⑤⑥⑦照录。

## 验证结果（只认实际输出）
- 零桥探针 `python -I evidence/parsers/probe_ctarget_names_ev.py --write`：**PASS=131 FAIL=0**；`--check`：**same=True**；双跑同哈希 `12850f76153a06812a8a9114d829c10f31d58524a34f6895c78725b74acf02e1`。
- 首跑 7 红全自身钉值缺陷（pin 长度参数与期望不符×2／push 站切片 1／slot14 站址三连偏移）逐笔对照生成器 raw 重算修正后全绿＝「自检红先核自己钉值」先例续证。
- 纯取证零码刀＝零 crates 触碰，cargo 门不适用；**全量未跑（多窗口令）**。

---

# 追记：同窗接续 R396（沿留①②④ 清账＋R395 两处勘误追记）

- **开工对账**＝落库基点 dc8c18bf（本窗 R395 提交）；ListSessions 零他窗挂本面；git log 零他窗消费＝自任接续零撞号。
- **清账面**：①FUN_6f6737c0（156B）＝attack/attackground 战吼确认体（FUN_6f33d980 门→节流计数 [0x6fb6a018] PRNG×4+4 重填→FUN_6f666d50→FUN_6f33bcb0(unit, 后缀 5=Warcry, &pt, 0, 0x10, 0)·ack 族组合件 E-0279 join）；①FUN_6f673640（83B）＝通用订单确认体（同门→FUN_6f33bcb0(unit, 后缀 2=Yes, &pt, 0,0,0)→布尔化）；②FUN_6f69feb0 双记录臂问题＝勘误销案（单记录 0xa0012，0xa0010 属邻接第二体 0x6f69ffa0→FUN_6f699f10）；④FUN_6f2735e0（1453B）＝订单 realize 体分类（"Realizing %s for player %d"→FUN_6f273290；全转录沿留）。
- **勘误追记**：R395①「FUN_6f69feb0 体含第二记录 0xa0010 @0x6f69ffcf」＝扫描窗越体界误归属（FUN_6f69feb0 真界 [0x6f69feb0,0x6f69ff93)）；连带更正「kind 0x100 含 0xa0010 回落臂」半句。R394 首参读法勘正候选补齐⑩尾站三 mov 字节钉（0x6f3a4e0c/0f/12）。
- **验证结果**：探针扩 S11 `--write` **PASS=174 FAIL=0**＋`--check` same=True 双跑同哈希 `e895d7c36c6859eab4737f63d0e50c9540d344133a58ca907015a68e8b106d61`；R396 段首跑 3 红全自身钉值缺陷逐笔修正；纯取证零码＝cargo 门不适用；全量未跑（多窗口令）。
- **沿留移交（R397 起）**：①CGhostImage 字段业务名全表（类布局专项）②FUN_6f2735e0 全转录与 [0x6fbb81d4] 语义③0xa0010 发送体 caller 面/ret 4 语义④FUN_6f33d980/FUN_6f677e90 业务名⑤R394 沿留③键码（运行期）⑥⑥⑦照录。
