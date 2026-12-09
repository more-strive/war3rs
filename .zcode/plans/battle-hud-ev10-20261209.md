# 任务记录：对局 HUD 线纯取证窗 HUD-EV10（E-0333 增补 HUD-EV10＝W10 沿留五面清账，对局台账 R210）

- **日期**：2026-12-09
- **窗口类型**：纯取证窗（零 `crates/` 触碰、零 War3.exe 启动/attach、零运行期探针、零视觉/OCR 推断、零行为代码、零新 E-ID）
- **开工基线与号位史**：
  - 开工 `HEAD`：`50d1b728551b3d221c023ee991effc2b62674f1d`（对局台账末节 R205＝HEROMISC-W；origin/main 同步；工作树干净）
  - 按任务书认领 **R206**＋增补标号 **HUD-EV10**（E-0333 档内 EV 班序第十，开工时全库未占用）
  - 班中变盘：R206（HEROMISC-W2）／R207（UNIT-CREATE-W）／R209（UNIT-ATTR-AEGM-W）三窗相继先落保号（R208 弃号），本窗按「先落保号、后到让号」让号实取 **R210**；提交前重读 HEAD＝`6454df43` 台账末节＝R209 核定
  - `War3.exe` sha256 `487622df…5e0f2`／`Game.dll` sha256 `e04d1716…0c3a` 双核对一致
  - REA 共享桥：`node D:/tools/rea-snapshots/rea-job.mjs --status` → 驱动未运行、Ghidra 桥冷（队列 1）；已报用户，本窗不预热、不投 job，全程零桥 capstone＋uc_emu32
- **目标与定谳**（全文见 `docs/evidence/e0333.md` 增补（HUD-EV10）节；五面＝W10 沿留清单逐项）：
  1. **层队列容器/登记/有序插入/出队**：CSimpleTop ctor 尾四层槽 eh 向量构造（FUN_6f771ab4，first=top+0x874、size 0x18、count 4）＝层槽 24B 六域 {块容量/提交/数据指针/粒度/计数/预留}；池名 `.PAVFRAMEPRIORITY@@`；入队 FUN_6f0b7670（76 条）＝**无序降序稳定插入**（新键>现存键即定位其前——手推「升序」被执行台 1751 步推翻）＋扩容 +8／粒度 FUN_6f0b70e0（≥0x40 封顶写回）／重分配 FUN_6f0b8280；出队 FUN_6f0b8a80（60 条）→FUN_6f0b86a0 移位删除→Storm!403 释放→捕获帧 slot24 通知＋清零→末节点注销层；缩容步 −8 对称。
  2. **激活＝调度布防**：激活 FUN_6f0b74c0（91 条四臂跳表）／注销 FUN_6f0b73b0（83 条）对偶；布防八站（FUN_6f057a90／FUN_6f058060）＝层0 id1/0x6f0b79a0、层1 id8/9/0xa（0x6f0b7a50/7bd0/7b10）、层2 id0xc/0xb/0xe（0x6f0b7fd0/7f40/80d0）、层3 id0x10/0x6f0b8160；**调度 id↔事件键全表**（十三安装器指令级复读；E-0164/E-0170⑤ 键域在档、id 列本窗新增；层布防八 id 键全等）；层 4＝汇总臂（[top+0x870] 旗）。
  3. **遍历消费体与帧侧**：八回调（层0 slot16 CCharEvent 0x40060067；层1 slot17/18/19 CKeyEvent 0x40060064/65/66；层3 slot22 CMouseEvent 拷贝 0x400500cd——FUN_6f058560 0x34B、+0x24/+0x28＝源坐标×(0.8,0.6)〔E-0313 FHDRV-EV5④ 互逆常数同体〕；层2 FUN_6f0b7fd0 树走查布防侧＝源事件 36B 存档 [top+0x8d4]/[top+0x168]=1/捕获帧换座 slot24→slot23；FUN_6f0b7f40/80d0 拖拽臂门 [top+0x170]）；首非零断链＋`sete al` 返 !handled；帧侧进/离层 FUN_6f0b95d0/9570＋slot26=FUN_6f0ba100／slot25=FUN_6f0b96b0 成对（52 张 RTTI 虚表 [vt+0x64]/[vt+0x68]）＋CSimpleFrame 关停体 0x6f0b8f30；**K21**＝EV8②「0x6f0ba0f0 13 字节」实测 15 字节＋1CC。
  4. **FUN_6f0e3970 写入体链＋Draw 基矩阵真源**：13B thunk＝设备单例 [0x6fbc5420] 槽 20 基 A setter（E-0254/E-0268/E-0304 在档链字节互证：FUN_6f0f11b0→FUN_6f0e71a0 3×movdqu 平拷 12 浮→ctx+0x13c＋脏旗 [ctx+0xbe0]）；读体对偶 FUN_6f0e3a00→FUN_6f0e7340／FUN_6f0e3910→FUN_6f0e70a0；槽 19 体影子脏检两臂；**K20**＝E-0295「全库 16 站」漏计 Draw×4＝指令级恰 20 站 12 宿主（callers 在档 11 宿主同漏）；**K19**＝Draw 头段 movaps/movups 六对＝恒等初值存储半，真矩阵源＝0x6f3a32ba call FUN_6f0e3a00 读设备基 A（0x6f3a32c5 读投影影子）——EV8④/注记十一 I3「显式输入」读法翻案；恢复 0x6f3a34a5/34aa/34b0；逐点状态块 pass1/pass2 站表。
  5. **顶右锚定（顶中假设证否）＋255B 复核**：锚原语 FUN_6f0bd8a0 六栈参＋CFramePointRelative 九点表（字节索引表 0x6f0ca7ac/8ac→三臂＋偏移×尺度；翻转旗归一；id 0=上左…8=下右；emu 52 向量位型对拍）＋父挂接 FUN_6f0bd750（锚0/8 偏移(0,0) 填满）＋布局链 0x6fb6641c/6420→FUN_6f0bd280；CGameUI ctor 锚表 19 站提取＝ResourceBarFrame 0x6f34ac5f 以名建（父＝SimpleConsole [CGameUI+0x428]）→**0x6f34ac85 锚2(上右)↔CGameUI+0xb4 锚2(上右) (0,0) 立即布局**＝屏上锚右上角钉定、由父域 ctor 代码施加（EV7⑥/EV8⑤/EV9「父挂接/走查域」沿留闭合）；255B 无字符串复核成立（全镜像 dword 引用各恰 1＋.reloc 同＋宿主 1191 条 155 绝对地址数据区 29 个零可打印串）。
- **证据 ID**：`E-0333`（`docs/evidence/e0333.md` 增补（HUD-EV10）节；零新 E-ID；勘误候选 K19/K20/K21 归归属窗裁决）
- **资源/REA 依赖**：零 REA job；`evidence/parsers/probe_e0333k_hud_ev10_static.py`（sha256 `b7e038c7…8a6f6`）221/221→`evidence/summaries/e0333k-hud-ev10-static.txt`（34,996 B，sha256 `0d8f242e…571a`）双跑同哈希＋`--check` 逐字节一致；`evidence/parsers/probe_e0333k_hud_ev10_emu.py`（sha256 `56fa9162…fff3f1`）43/43→`evidence/summaries/e0333k-hud-ev10-emu.txt`（7,456 B，sha256 `3bc46517…996a`）三跑同哈希＋`--check` 逐字节一致
- **查库命中**（零重复取证）：E-0254/E-0268/E-0295/E-0304（基 A 设备槽链）；E-0164/E-0170⑤（安装器键域）；E-0313 FHDRV-EV5④（×(0.8,0.6) 互逆常数）；E-0147/E-0209⑥（FUN_6f324ad0）；E-0264（锚原语 347 站基数）；EV7⑥/EV8⑤/EV9 沿留原文零触碰
- **实现范围**：纯取证与账目登记（e0333.md 增补节＋EVIDENCE 行 token＋TRACKS TR-BATTLE 链头段＋台账 R210 节＋两探针两摘要＋本记录）；落码契约 **C-EV10-1..6** 交后续消费窗（层槽六域/降序插入／出队＋布防八站＋id↔键／八回调遍历／minimap 基矩阵修面／宿主矩形锚算式登记／255B 零行为登记）
- **未决项**：布防八调度 id 业务名；帧侧进出层 8 宿主业务语义；FUN_6f0b8980 体级；[0x6fbba120] 运行期初值（镜像 0.0）；cursor_info[8..10] 与内层四目标深体（EV9 维持）；cls1 重试域深体（EV8③ 维持）
- **坑实录**（详见 e0333.md 增补节）：手推升序被 1751 步推翻；cookie 核替身须透传 eax；unicorn 同址自改码 TB 缓存（换址规避）；模型输入须 f32 舍入（0.1f+0.6f=0.70000005f）；32 位 disp32＝绝对址；回扫入口判据补「对齐∧被引用∧前 1 CC」形；capstone 操作数空格形
- **验证结果**：
  - 静态探针 **221/221** PASS（首跑至全绿历 5 轮自纠：cover 区间、入口判据、安装器 imm 正则、槽 ctor 钉值、锚表提取栈深度——实录 `.local/battle-hud-ev10/static_run*.txt`）
  - 执行台探针 **43/43** PASS（历 12 轮：降序翻案/cookie eax 透传/TB 缓存换址/E4.8 eax 语义/E5 f32 输入——实录 `.local/battle-hud-ev10/emu_run*.txt`）
  - 两摘要 `--write` 双跑同 sha256＋`--check` 逐字节一致；`evidence_index_format` 定向实跑读数见下（提交前）
  - **全量未跑（多窗口令 2026-12-05）**；零 `crates/` 触碰
- **账目**：`docs/evidence/e0333.md` 增补（HUD-EV10）节（直列追加纯 LF）＋`docs/EVIDENCE.md` E-0333 行增补 token＋`docs/TRACKS.md` TR-BATTLE 链头 R210 段＋`.zcode/plans/battle-parity-ledger.md` R210 节（三共享档 BLOBFILE 自提交时 HEAD 字节构造）＋本记录
