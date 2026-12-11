# SPLAT-STRIP-EV7 任务记录（世界渲染线纯取证窗，2026-12-11，w44 第 69 轮）

## 目标

SPLAT-STRIP-EV6 §G 沿留七项一次铺满（纯取证，零行为代码）：

1. `0x6f6b2b50` 八族共享前驱体（vt+0x98 slot38）体转录＋`FUN_6f76f5a0` 安装体全调用形。
2. `CAgentBaseAbs+0x54` 写方族——写方与业务对象类型。
3. `FUN_6f66edb0` 快路后半段变换链（区分已证静态链与运行期未证行为）。
4. 八族 vtable 其余相关槽（禁凭类名推断业务语义）。
5. GL slot13 体界 `[0x6f0e7440,0x6f0e74da)` 154B 定界＋`0x6f0e74e0` 归属。
6. slot5 尾段长度记法（真体／填充／相邻体）。
7. `'u3sw+'` 与立即数字节 `'u3w+'` 的字符串长度与型签记法疑点。

纯取证窗：零 crates/ 触碰、零 REA job（全部定谳面字节级可证＝EV3/EV5/EV6 先例）、
零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 emu 台。

## 号位

开工实读台账 `.zcode/plans/worldrender-parity-ledger.md` 末节＝第 68 轮（SPLAT-STRIP-W6 `142d85b1` 已落库），
本窗顺延认领**第 69 轮**；班中零并行落库。

## 基准身份（动前 certutil 实跑一致）

- War3.exe sha256 `487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2`
- Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`
- 哨兵 `python -I scripts/window_stage.py sentinel --fix` → clean

## 证据 ID 与查库命中（命中即引，零重复取证）

E-0313 全系（EV2 §E／EV3 §D §G／EV4 §C §D §F／EV5 §A §E §F §G／EV6 §A–§F）；E-0240（CUnit
vftable 0x6fa4a704／COL 0x6fac2c58 在档互证）；E-0250（行37 vt+0xa0／行45·840 槽46 位置提供者／
行312 vt+0xe4·vt+0x118／行469 52 槽族口径勘正）；E-0253（槽46 互证）；E-0256（CUnit 单位体）；
**E-0267 §4（[CAgentBaseAbs+0x54] 目标对象／槽8 标签转发器／槽6 路由体 0x6f042c20 在档）**；
E-0226（D3d 槽12/13 对偶域）；WSIM-EV5 对账 R232（FUN_6f037350 双表解析器在档）；E-0011（FUN_6f0e7d10
主窗创建）；E-0106（基表 slot17 帧调度）；E-0174（帧统计滚动体）；E-0018（int→double 修正表）。

## 定谳范围（七面全闭；详情见 e0313.md 增补（SPLAT-STRIP-EV7）§A–§G）

1. **面1**：`FUN_6f6b2b50 [0x6f6b2b50,0x6f6b2bad)＝93B`＝八族 **vt+0x98 slot38 共享前驱体**
   ——语义＝按记录 id 的索引色衰减/夹取更新（`[vt+0x88]` 取 id→−1 门→`FUN_6f76dee0` settle→
   `[vt+0x94]` 取字节量→`sub`＋`cmovs` 负差夹零→`FUN_6f76f580` sister 壳回写）。E8/E9 直接调用
   **零站**；dword 引用**恰 9 站全在 .rdata**（1 站 CRope@@ 基表 0x6f9b618c+0x98＋8 站八族主表 +0x98）。
   `FUN_6f76f5a0 [..,0x6f76f5b8)＝24B`＝`push [ebp+8]`（父 this）/`push edx`（回调体）/`push ecx`
   （记录索引）→getter `FUN_6f766760`（TLS 单例 0x6fbee150）→`FUN_6f87b200`（`[rec+0x88]=ctx`＋
   `[rec+0x84]=callback`，ret 0xc）→`ret 4`。sister 壳 28B→`FUN_6f87b1e0`（`[rec+0x38]=color`，ret 8）。
2. **面2**：`CAgentBaseAbs+0x54`＝**引用计数对象指针**（setter `FUN_6f03aa50` 24B：`test`→
   **`inc [eax+4]`（TRefCnt）**→`mov [ecx+0x54],eax`；零支直存 0）。构造清零站 0x6f039d91。
   写入口＝**vt+0x30（slot12）0x6f03a8b0→`jmp 0x6f03a390`**（21B：`[this+0x10]`→`FUN_6f02f1e0`→
   `FUN_6f03aa50`）。**唯一读方＝槽8 `FUN_6f03a3b0`（150B）**：13 键 4CC 白名单→`mov ecx,[ecx+0x54]`
   →`call [eax+0x18]`（槽6 转发）。E8 写方全谱恰 4 站。同偏移**异类** bit1 旗 setter
   （`FUN_6f046410`/`FUN_6f046430`）已隔离登记＝泛型偏移不可跨类统一。
3. **面3**：`FUN_6f66edb0 [..,0x6f66ee78)＝200B` 站序全录（`FUN_6f66ed10`→`[0x6fbb81d4]×2＋
   [0x6fbb81d8]`→`[ctx vt+0xb8]`→`[provider vt+0x1c]`→`FUN_6f8826f0`→`FUN_6f4df530`→
   `FUN_6f669be0`→三次软加 `FUN_6f0529d0`）。三体逐站：`FUN_6f66ed10`（160B，`[ctx+0x230..0x23c]`
   四域＋`+0x234` 经 `xor 0x80000000`）／`FUN_6f8826f0`（`cmp [ebp+0xc],0`→`0x6f773db0` 取负→
   `FUN_6f054150` 四元数→矩阵装配）／`FUN_6f4df530`（八域逐对 `FUN_6f0527e0`＋两两软加＝旋转×平移
   复合）／`FUN_6f669be0`（186B，`FUN_6f03b720` 附着点默认体＋`[ctx vt+0xe4]` 速度 x87 `fstp`＋
   `test [ctx+0x20],0x1000` 三轴世界偏移）。**运行期未证四点显式声明**（两全局静态不可读/零写指令/
   槽46 成员地址运行期取值/三体数值正确性）。
4. **面4**：八族主表**实测 42 槽**（+0x00..+0xA4；**CMissileDrain 43 槽**，+0xa8 为真槽 0x6f5b6340）。
   共享槽 **24**、差异槽 **18** 全表登记（只登记地址，不推断业务名）。**表尾 dword 因族而异**
   （COL 头 InstanceGenerator<T>／ASCII 字符串区 `CAbility…`／多一槽），不统一按「辅表」读。
   继承链本窗新读：八族→CRope@@→CAgentWar3@@→CAgent@@→CObserver@@→TRefCnt@@。
   **E-0250「52 槽族口径」对本族不成立**（52 槽属 CMissileBounce，E-0250 行469 已勘正）。
5. **面5**：slot13 实体 `[0x6f0e7440,0x6f0e74da)` **154B** 复核无误（`cvttss2si [dev+0xbf0/0xbec]`
   →`MapWindowPoints(0,[dev+0x578],…)`→`movdqu`→`ret 4`；74da..df int3×6）。**`0x6f0e74e0` 归属勘正**：
   其唯一全段 dword 引用＝`0x6f95d96c`＝**GL vtable 0x6f95d960+0x0c＝slot3**（与 slot13 相隔 10 槽）；
   体 `[0x6f0e74e0,0x6f0e75f0)`＝**GL 设备 vt slot3 体**（基 slot3 复制→`call FUN_6f0e7d10` 主窗创建→
   **`mov [dev+0x578],eax` 站 0x6f0e7512**→GetDC 链→七字段→`ret 0x14`）。D3d slot3 `0x6f0ebf70` 同构对偶
   （HWND 写站 0x6f0ebfc8）。EV6 §D「下一函数」记法只对了「是主窗创建体」，漏了槽归属层。
6. **面6**：slot5 尾段 `[0x6f87ada8,0x6f87af3f)` **端点差 407B（0x197）**；capstone 线性反汇编
   **90 条指令逐条累加 407B 恰等于端点差**，首条起于窗首、末条 `8b7760` 3B 恰止于 0x6f87af3f
   ——零填充零空洞。**EV6 §E「245B」记法不成立**（ADA8+245 与 AF3F−245 均落指令中段、窗内无
   245B 对齐子段）。三段结构＋游标＋循环门＋出口装载逐段登记；0x6f87af3f 起属下一段（叶体调用段）。
7. **面7**：全文件 `'u3w+'` **3 处**（0x6f667471/0x6f66adb1/0x6f67693d，均 `.text` imm32 片段）、
   `'u3sw+'` **零处**。`0x2b773375`→LE `75 33 77 2b`＝`b"u3w+"`（**4 字节**）；双 getter 体
   `b8 75 33 77 2b c3`＝`mov eax,0x2b773375; ret`。⇒ 型签是 **4CC**，`'u3sw+'` 记法属笔误（多插 `s`）；
   类名字义不推断（E-0250 口径不变）。

## job/探针读数与哈希

- **零 REA job**（全部定谳面字节级可证；共享 spool 未投递）。
- 探针 `evidence/parsers/probe_e0313t_splatstrip_ev7_static.py` sha256
  `e4a79bf01dbd44ae709f35839840b7cbc6e90efce63af5f3fe96f749d046ade6`，**211/211**。
- 摘要 `evidence/summaries/e0313t-splatstrip-ev7-static.txt` 24,918 B，**双跑同哈希**
  `14e13b117317afa740eae8d2ad7d12c4c5cb9677c481d6f36e48acc40f0a55bb`（`--write` 两次实跑一致），
  纯 LF 358 行。
- 探索脚本 `.local/render-splat-strip-ev7/`（explore*.py／追加器）不入仓。

## 班中实录（首跑 6 红全为自检钉值笔误，逐条机械修正后绿）

① `PeImage` 无 `rd` 方法（EV6 探针自带）→ 本窗按 `va2off` 自建；
② `u32` 对非映射地址抛 AssertionError → 改返回 None（面4 表尾 ASCII 区会命中）；
③ TLS 单例立即数钉错对象（该常量在 `FUN_6f770f50` 不在 `FUN_6f766760`）→ 改钉 0x6f770f50；
④ 管理器 ctor 清零断言写错（12 dword 的编码式被我写残）→ 改首指令＋尾 ret 双钉；
⑤ `CMissileDrain` 主表**真实 43 槽**（我初按八表统一 42 断言）→ 改 7 表 42＋Drain 43 分别断言，
   并把 §4.5 从「各表都有辅表 COL 头」改写为「表尾数据因族而异」（三族是 ASCII 字符串区）；
⑥ `raw_vt_end` 字节钉 `506b2b6f` 是**读反**（实际 `502b6b6f`）→ 改正；
⑦ 面5 IAT 站用 `e8_target` 解码（是 `ff 15` 间址不是 `e8`）→ 改按字节钉＋注明运行期绑定。

## 未决项（沿留移交，e0313.md 增补 §H 七项）

八族 18 差异槽槽体内部／CAgentBaseAbs+0x54 槽6 接收方类名（E-0267 记 CTriggerRegion，跨档不重证）／
两全局运行期初值与写方／`FUN_6f66ed10` 朝向语义与 +0x230..0x23c 四域业务名／表尾异质数据完整解读／
驱动宿主运行期接线（EV5 §F 原样，归驱动窗）／设备带登记面（产品不建模）。

## 验证

纯取证窗零测试面零 crates 触碰；全量未跑（多窗口令 2026-12-05）。探针 211/211＋摘要双跑同哈希为唯一门。

## 文件域（本窗六件）

`docs/evidence/e0313.md`（增补 SPLAT-STRIP-EV7 节，纯 LF 1759→1867 追加守恒）＋
`evidence/parsers/probe_e0313t_splatstrip_ev7_static.py`（新件纯 LF）＋
`evidence/summaries/e0313t-splatstrip-ev7-static.txt`（新件纯 LF 358 行）＋
`.zcode/plans/worldrender-parity-ledger.md`（第 69 轮节，纯 CRLF 追加守恒）＋
`docs/tracks/tr-render.md`（前沿行双锚手术，行数守恒）＋本任务记录。

零 `evidence/raw`、零 `evidence/jobs`（无 REA job）、零 EVIDENCE.md/TRACKS.md（索引 token 归收班窗，
EV5/EV6 先例）；他窗在途件零触碰零卷入；零 dist/.local 入仓面。
