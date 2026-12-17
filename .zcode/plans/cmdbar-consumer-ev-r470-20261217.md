# CMDBAR-CONSUMER-EV-R470 任务记录（battle 台账 R470；2026-12-17）

## 目标

续棒令（R469 落库 ccc5970b 后）＝R469 沿留⑤承接 R467 沿留①「四帧侧消费体体级＝按钮内容写边
（FUN_6f4a12b0/6f4af640/6f528cb0/6f570190）＝消费侧转录批」（e0333 EV7 沿留①·取证窗）。
纯取证零码：零桥 capstone 真字节直读（桥冷＝驱动未运行，不投 job 不预热）。

## 对账与取号

- 续棒令快照末节 R469；fetch 后 HEAD=origin/main=5d34d6c2（RENDER-GEOS-EV 收班笔·render 域与本刀
  零交集）＝台账真身末节现读 **R469**（本窗前刀）＝取 **R470** 零撞号。
- 基准哈希核符：Game.dll sha256 e04d1716…0c3a（探针 S0 断言）。
- 桥自核：rea-job.mjs --status＝驱动未运行·Ghidra 桥冷＝零桥 capstone 通道（先例
  probe_e0333_cmdbar_ev7.py／zero_disasm_func.py）。

## 查库先行定谳（命中即引用·零重证）

| 体 | 在档状态 | 处置 |
|---|---|---|
| FUN_6f570190 | **e0264 增补十四**（SPRITE-UNLOAD-EV·render R113）全形在档＝[0x6f570190,0x6f570337) 423B/159 条·thiscall 5 栈参 ret 0x14＝每载卸放发射体 | 引用即闭（extent 起点字节验 558bec＋终端 ret 0x14 @0x6f570334＋EV7 站 0x6f57025d ∈ extent） |
| FUN_6f4af640 | **e0264 增补十六②(b)** 全形在档＝[0x6f4af640,0x6f4af922) 738B/246 条·ret 8＝范围钳制点序执行体（站 0x6f4af77b＝FUN_6f359ff0「谓词」＝本窗 join 补名 is_dirty） | 引用即闭（extent join 站 0x6f4af77b ∈ extent） |
| FUN_6f4a12b0 | 零 own-body 在档（仅 EV7 站级＋REA raw caller 表） | **真空洞→本窗首录** |
| FUN_6f528cb0 | 零 own-body 在档（同上） | **真空洞→本窗首录** |

## 定谳（详 docs/evidence/e0333.md 增补 CMD-BAR-EV8 节）

- **FUN_6f4a12b0**＝[0x6f4a12b0,0x6f4a13e5) 309B/115 条·thiscall ret 4＝能力 Update 发射臂：
  入闸 FUN_6f3e0b60(arg1)（非零直退）→[ebx+0x30] 惰取 fallback FUN_6f038ae0→vt+0xb8
  （&out，disp32 形）→FUN_6f03b720→getter 对 FUN_6f4b9c90/6f4b9d00→类型谓词 FUN_6f65b3c0
  三站 cmovne pairing（esi/edi 双候选按 ==2 门序换选）→[edi+0x30]==2 门＋esi 非空门→
  FUN_6f634b40 高度采样（E-0310 join）→FUN_6f668700(1,0)＋FUN_6f030e80 可见性门（返零拒）→
  **is_dirty 轮询站 0x6f4a1380→FUN_6f359ff0**（EV7 既钉复钉）→FUN_6f3f6920(this,&out,[this+0x50],4)
  →FUN_6f052f30 朝零截断→**13 push 信封** {&pt×3,0,高度×2,0,0,1,1,!dirty(sete al),0,intArea}→
  **FUN_6f41bd50**（零在档·沿留；ecx=edi host·edx=候选）→施加返零→**eax=0x4c**／非零→返 0
  （双出口；0x4c join＝e0264 增补十六⑧(b) 发射核返 0 双义）。
- **FUN_6f528cb0**＝[0x6f528cb0,0x6f528dc4) 276B/104 条·thiscall ret 4＝同族 Update 发射臂：
  入闸 FUN_6f3e0e30(arg1,1)→**arg1==[vt+0x438] 槽值门**（jne rel32 直退）→[esi+0x30] 惰取→
  **[host+0x200]≤0 门**（cmp imm8 形 7B＋jg rel32）→vt+0xb8→FUN_6f03b720→FUN_6f634b40→
  FUN_6f668700(1,0)/FUN_6f030e80 门→**FUN_6f02a380 门**（ecx=0x6f951b14·edx=0x6f9eed78·返零→0x4c 支；
  启动带既档宿主·语义沿留）→**is_dirty 轮询站 0x6f528d6a**→FUN_6f3f6920(…,-1)→FUN_6f052f30→
  **FUN_6f545390 预备站**（零在档·沿留；ecx=this·13 push·ebx=!dirty×2 双槽）→**FUN_6f41bd50**
  （edx=预备结果·ecx=host·信封栈复用）→同双出口（0x4c／0）。
- **FUN_6f4a15f0 包装体**（caller 面）＝[0x6f4a15f0,0x6f4a1652) 98B/37 条·ret 4＝Update 槽分派包装：
  FUN_6f528cb0 先行（返非零即透传）→返零→[esi+0x30] 惰取→vt+0xb8→FUN_6f03b720→sub esp,8
  栈上 8B 点值拷贝→FUN_6f631570 点校验（零在档·沿留）→败→**eax=0xcf（本窗新见失败码）**。
- **caller/表位三通道**（E8+E9 双码＋imm32 .text＋全镜像 dword）：6f4a12b0 三通道全零＝.rdata
  dword 恰 1 @0x6f9cf868（vt-only·vt-only 进入先例形）；6f528cb0 E8 恰 1＝0x6f4a15fc∈FUN_6f4a15f0
  ＋全镜像 13 表位 {0x6f9ae494…0x6fa48aa8}（vt/表形态逐槽邻域＝按需）；6f4a15f0 三通道全零＝
  .rdata dword 恰 1 @0x6f9c8780（vt-only）。两表位邻域 dword 同构（0x6f40e6xx/0x6f3e0cxx 带）＝
  平行能力类 vtable 对（槽号归属＝vt 基定位按需沿留）。
- **家族语义精化（不翻 EV7 原文）**：EV7 ②「轮询 is_dirty→脏则重算按钮内容」压缩读法精化＝四体的
  is_dirty 轮询结果＝**发射信封 !dirty 参（sete）**——按钮内容重算在施加链下游
  （FUN_6f41bd50/FUN_6f545390＝沿留 callee 体）；四体共同形＝门链→is_dirty 轮询→面积 int 化→
  信封→施加→0/0x4c 双出口。

## 验证

- 探针 `evidence/parsers/probe_e0333_cmdbar_consumers_r470.py` **87 PASS / 0 FAIL**
  （S0 sha 门＋S1 6f4a12b0 extent/站钉 33 断＋S2 6f528cb0 extent/站钉 31 断＋S3 包装体 11 断＋
  S4 caller/表位三通道 9 断＋S5 既档 join 5 断）。
- `--write` 双跑同哈希 sha256 `3e5322ce55cb41d3f4a073a4c2dfaceab06809f5ff79957e0416138ba086b448`
  （摘要 `evidence/summaries/e0333-cmdbar-consumers-r470.txt`）；`--check` 复跑 same=True。
- 自检红两轮 14 笔全自身钉值缺陷（首轮 12：vt+0xb8 disp32 形三处／cmovne modrm／jne rel32 形／
  cmp 起址＋形式／mov edx·ecx 地址互换／sete 操作码 0f93→0f94／入口 esp 常量 14→0c／拷贝域
  字节误写／表位数早扫切片截断 8→13；次轮 2：cmp 起址 0xcec→0xcef＋imm8 形 7B／拷贝域 5B 截写
  6B）＝机器读数为准逐笔修正钉值零改动＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates（cargo 门不适用）；零 REA job（桥冷零桥通道）；零 War3.exe 启动/attach；
  零运行期探针；零视觉判读；零 unicorn/执行台。全量未跑（多窗口令）。

## 账目

docs/evidence/e0333.md（增补 CMD-BAR-EV8 节·BLOBFILE 自 HEAD blob 尾追加）＋battle 台账 R470 节＋
docs/tracks/tr-battle.md（前沿行 R470 置顶·R469 降前序）＋探针/摘要两新件＋本任务记录新件。
EVIDENCE.md/TRACKS.md 索引 token 零触碰；crates/ 零触碰；他窗在途件零触碰。

## 沿留移交（R471 起）

①FUN_6f41bd50/FUN_6f545390 own-body（施加/预备核·按钮内容写边下游·按需）②FUN_6f631570
点校验体（按需）③FUN_6f3e0b60 入闸体（按需）④6f528cb0 全镜像 13 表位的逐槽邻域与 vt 基归属
（vt 域窗按需）⑤0x6f9cf868/0x6f9c8780 两平行 vtable 槽号定位（vt 基 COL/RTTI·按需）⑥FUN_6f02a380
门语义（启动带既档宿主·域窗按需）⑦0xcf/0x4c 失败码业务义（运行期/对局域沿留）⑧R469 及更早
沿留原样＝消费侧转录批就此闭合·本刀落库即收班不自任接续。
