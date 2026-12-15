# GSFIELDS-EV 任务记录（2026-12-16，menu 台账 R419·续棒自任接续刀）

## 目标

R418 沿留移交 R419 起第①件＝E-0287 增补 M 沿留① 三件清账＝GS+0x2c 写方普查＋
[GS+0xc]==4 态门体级＋[GS+0xb0] 域语义。纯取证零码·零桥 capstone 通道·零 REA job·
零 War3.exe·零视觉判读。

## 证据 ID 与依赖

- E-0287 增补 M（事实 M7/M8 既有钉＝R415 登记窗 d43c110e）：沿留① 原面＋M8 双路只读复核。
- E-0109 事实②（GS ctor 0x6f27ed60/0xb4B/单例 DAT_6fbe4fe0）＋事实①（GS slot3）＋事实⑥
  （DistFile 完成+Auth 体 FUN_6f284140）：引用＋勘误候选⑥（ctor 字段面偏移基错位）。
- 事实㉝（GS+0x28 REBUILD 写站·FUN_6f282b40）：站复钉＋方法形翻正（edi=ecx thiscall）。
- ev-p0-pagebind-bindtables 摘要行 287（FUN_6f2820b0==4 对局型门旧名）：旧名与体级对合。
- e0331（FUN_6f2e1400 GameChatroom 编排 caller 语境）＋e0125 摘要（StartGame=FUN_6f2dc570
  ·0x6f2dc645 test 站宿主）。

## 未决项

- [GS+0x2c]（本地玩家记录序号 dword）静态五通道零写方＝**恒 0 假设（房主视角）**待运行期
  他机裁决；深指针副本/块拷贝通道静态未证＝沿留。
- GS 方法集 18 函数逐体业务名（按需取证窗）。
- e0109② 勘误候选⑥裁定（归其窗）。
- R415 沿留②–⑥原样接转（本窗零触碰）。

## 实现范围（纯取证·零 crates）

- evidence/parsers/probe_e0287_gsfields_ev.py（新）：流跟踪（GS 源对 {FUN_6f281460,
  FUN_6f2821e0}＋拷贝传播＋调用点 GS 传参＝ecx thiscall/首栈参）＋方法发现迭代至不动点
  （18 函数）＋[GS+0x2c] 写方五通道普查＋三域写站/读站字节钉＋ctor 字段面逐站钉＋零填充
  常量验证＋==4/test 比较站窗钉。VERIFY 40/40·双跑同哈希 f9109951…3157。
- evidence/summaries/e0287-gsfields-ev.txt（新·287 行纯 LF）。

## 定谳摘要（详见 e0287.md 增补 N 事实 N1–N5）

1. [GS+0xc]＝对局型 dword：FUN_6f2820b0=两指令薄壳（==4 在 caller 恰 3 站）；写方
   FUN_6f2822d0 站 0x6f2822d9·唯一 caller 工厂尾段 0x6f2814f6·值=factory edx 参；写后
   FUN_6f282b20 ==0→1 谓词；非零 test 站 0x6f29d0d0/0x6f2dc645。勘误候选⑤（M7 措辞）。
2. [GS+0xb0]＝DistFile 完成 Auth 子码 dword：FUN_6f284140（GS thiscall）站 0x6f28420d
   写 4（+0xac=1 同簇·cmp 0 守卫·回读）；读者 FUN_6f2e1400 一臂值→FUN_6f2e4d20 实参＋
   二臂 ==4（0x6f2e14ca）→push 0x200 回退族＝非旗。
3. [GS+0x2c]：五通道零写站（disp32 全引擎 0／740 disp8 站 GS 锚宿主 0／setter 壳 0／
   方法集内 0〔读站 7〕／GS 指针缓存 0）＝ctor dword 0 唯一初始⇒恒 0 假设沿留。
4. GS ctor 字节级字段面＝[+0xc]=6／[+0x44..0xa4)=dword 0xc×24（movdqu 源常量
   [0x6f975750]=0xc×4 非零）／[+0xa4]=1／[+0xac]=0／[+0xb0]=0＝e0109② 偏移基错位勘误
   候选⑥；[+0x14..+0x29]=FUN_6f282b40 REBUILD 写。
5. FUN_6f281460＝懒建工厂非薄壳 getter（翻正）；GS 方法集不动点 18 函数。

## 验证结果（实际输出；多窗口令＝定向口径，全量未跑）

- 探针 `--write`/`--check` 双跑同哈希 `f9109951…3157`·VERIFY ok=40 bad=0（纯取证零
  crates·cargo 门不适用）。
- evidence_index_format 定向套件实跑＝见台账 R419 节（索引 token 本窗零触碰·套件保绿）。
- 摘要 287 行纯 LF（CR=0）。

## 账目

- 本件任务记录（LF 新件）＋docs/evidence/e0287.md 增补 N＋台账 R419 节＋tr-prefs 前沿行
  R419 替换（三档 BLOBFILE 自 HEAD blob 纯 LF·显式 --base）＋探针/摘要两新件。
- 工作件留 .local/teamsetup-bind-w/ 不入仓；EVIDENCE.md/TRACKS.md 索引 token 零触碰；
  他窗在途件零触碰零代修零卷入。

## 自检红实录（先例续证）

- capstone 渲染串比配（`[ecx + 0xc]` 带空格/dword ptr 前缀）×3；
- push mem 误判 W（FUN_6f285bb0 [esi+0x2c] 实为 push 实参读）；
- GS 源漏 getter 调用返回（getter 间接访问簇）；
- disp8 负界（`[ebx + 0xc]` 解析正则缺 -0x 形）；
- heredoc 反斜杠字节面三度（`\x55\x8b\xec`→`U<0x8b>ì`／`\xf9`→ù／fromhex 切片奇长）＝
  记忆在档坑再证，全部改行索引脚本＋Write/Edit 工具承载；
- 串比较尾随空格×2。
逐笔对真字节/真行为修正后 VERIFY 40/40 绿。
