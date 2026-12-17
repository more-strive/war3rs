# DOTA-CINEGATE-EV 任务记录（2026-12-17·battle 台账 R471·续棒取证窗＝R468 沿留②③）

## 目标

续棒令：R468 沿留②「CinematicPanel 触发源＝FUN_6f392740 是否过场使能」取证（e0328 域）＋余力顺带沿留③补间四体（U-H3 raw MISSING）。零桥 capstone＋PE 直读；零 REA job（桥冷判活实测）零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞成立）

- FUN_6f392740 既档面＝e0209.md L205「CinematicPanel@0 蹦床 6f3a5b10 无条件尾调 FUN_6f392740（11B 首指令即 E8）」＋e0209d17-arm-bodies 摘要（fun_calls: 6f392740,6f3a5b10）＋e0303b 两 raw（alpha reader 普查语境）——**own-body 全形未档＝空洞成立**。
- 补间四体（FUN_6f32e050/6f32e080/6f322670/6f322330）全库零 own-body（仅 e0313g/h 写站谱 disp32 引用＋e0118/e0129 邻域语境）＝空洞成立。
- R469 已被 NORMBOX-W 先落（可写刀③闭）＝本窗让号实取 R470。

## 取证范围（零桥探针六段）

1. **E1 FUN_6f392740 own-body** [0x6f392740,0x6f39278d) 77B/18 条 ret·ecx=this CGameUI·无门无分支：两子对象清理（[+0x16c/0x188]→FUN_6f7c0420）＋user_ui [+0x1b0]/控制权 [+0x1ac] 各传 0 调 FUN_6f0aa130＋[+0x1a4] vt+0xd0 隐 op＋[esi+0x168]=0。
2. **E2 蹦床** 6f3a5b10 3 条 11B（call 6f392740→mov eax,1→ret·e0209 复钉）＋蹦床 caller 宿主 FUN_6f39fca0（55 8b ec 序言实证）。
3. **E3 caller 普查三通道**（E8/E9 遍历解 rel 验目标＋imm32 模式）：FUN_6f392740＝E8 恰 3 {0x6f3564e6∈ShowInterface 显示支/0x6f3a5b10 蹦床/0x6f3b3383∈FUN_6f3b3370}＋E9 恰 2 {0x6f34edef∈0x6f34edd0 选择器/0x6f3a2adb∈0x6f3a2ad0 尾跳包装体}＋imm32 零；蹦床＝E8 恰 1 {0x6f39fcc3}。
4. **E4 containment 五站**：0x6f3b3383∈FUN_6f3b3370 [..,0x6f3b3529) 441B ret 0x1c；0x6f34edd0 无序言选择器（[+0x3f4] pop+jmp 0x6f3924a0／[+0x400] pop+jmp 6f392740）；0x6f3a2ad0 尾跳包装体 16B 无 ret；其余两站既档域。
5. **E5 补间四体**：6f32e050 41B/6f32e080 56B（清理形·忙位 2·E-0129 同构槽域）；两臂 6f322670/6f322330 各 160B/40 条 ret 0x10＝同构对 diff 恰 5 站（三 jcc 目标＋[+0x158]=1/0＋[+0x15c]=1/0）＋等值门 0x6f950d84=0.0f＋注册原语 FUN_6f7c0480（E-0129 同款）＋GetTickCount thunk FUN_6f154da0 既档。
6. **E6 e0328 HEAD blob join**（EV3 四态段＋U-H3 记法在档断言）。

## 定谳

①**FUN_6f392740＝过场 UI 面复位/清理体（值域零）·「过场使能」语义候选否定**（无显示 op——[+0x1a4] vt+0xd0=隐）。②**触发源定谳**＝caller 五站全落「过场 UI 清理」语境：CinematicPanel slot0 事件臂（蹦床）触发的是**复位**（非显示）；面板显示 op 面归 0x6f34e0c0 域（FUN_6f38f4c0 既档）——R468 沿留②闭合。③**补间四体闭合**＝EV3「FUN_6f322670 等补间」＝UI 补间状态机注册面（两臂同构对·注册原语同 E-0129）——R468 沿留③闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev.py`：**70 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `8dca03180b19b19c30ff085e9cb50251c7fb35c6a2af40bc256a10cb1b029b6a`（摘要 884B 纯 LF）；`--check` 复跑 PASS 70 FAIL 0。
- 自检红四轮全自身面：capstone `ret` op_str 尾空格；生成器解包 `_` 遮蔽（`if _ == ".text"` 判到 rsize）；尾跳体 extent 穿界（disasm_func 加 jmp 停止条件）；diff 站数漏第二 je（真 diff=5 站＝3 jcc 目标＋2 mode 位）；门常量期望 1.0f 错（机器读数 0.0f）。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- 初 fetch 后台账末节现读 R469＝初取 R470；班中重 fetch CMDBAR-CONSUMER-EV 先落库占 R470（9ec0ce4f＝R467/EV7 沿留①四帧侧消费体转录批·与本窗 CinematicPanel 触发源面零交集）＝**撞号让号改取 R471**（全量改号回放·台账末节现读 R470）。
- e0333.md 零触碰（NORMBOX-W 域）；crates/ 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补节·盘面 w/lf 直追加）＋battle 台账 R470 节＋docs/tracks/tr-battle.md（前沿行 R470 置顶）＋evidence/parsers/probe_e0328_cinegate_ev.py＋evidence/summaries/e0328-cinegate-ev.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev/ 不入仓。
