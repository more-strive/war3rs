# BATTLE-CMDBAR-EV3 任务记录（battle 台账 R424·CCommandBar ctor 全形＋12 键网格）

- 身份：war3rs 对局线取证窗（纯取证零码；零桥 capstone 通道；GLM-5.3-Flash）。
- 目标：清 R423 沿留①（装配链终裁·锚面推进）——DOTA_STATUS §3「点选酒馆→
  命令卡」缺口的取证续刀。
- 开工对账：fetch 后 HEAD fc21599e（R423 本会话前刀·origin 同点）；台账末节
  R423＝取号 R424 零撞号。`Game.dll` `e04d1716…0c3a` 探针 S0 断言一致。零
  REA job（零桥通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- 证据 ID / 依赖（命中即引零新 E-ID）：R423 增补 CMD-BAR-EV2（vt 基/构造链）、
  E-0333 ⑤+F3（成本条/析构对）、E-0140+R437（bd960 锚面族）。
- 取证范围与结论（详见 e0333.md 增补 CMD-BAR-EV3）：
  1. CCommandBar ctor FUN_6f37fc80 396B 全形：基构造→vt 站→双子对象→网格布局
     FUN_6f0bb0f0(3,4)→锚面族三常数→**12 格循环（esi 0..3×edi 0..2＝命令卡
     3 行×4 列）**：alloc 0x1b8（tag=0x6f9900a0＝PDB 串地址）→CCommandButton
     ctor FUN_6f37fe10→挂父 FUN_6f0ba730→尾门惰建代理（名串 0x6f98b7fc）。
  2. CCommandButton ctor＝FUN_6f37fe10 定谳（vt 装载站 0x6f37fe4c＝
     mov [esi],0x6f98f6a8；基 ctor FUN_6f383ea0(bar)；+0x190 bar 背针 ctor
     清零）＝0x1b8 格对象＝CCommandButton 实例（上轮 imm32 扫假零＝recon
     变量遮蔽 bug 实录修正）。
  3. 总控 FUN_6f3655d0 E8 域目标谱＝0x6f361a00..d00 每 0x40 步距命令 handler
     带（14+ 函数）＋CGameUI getter×14＋相机 getter＝每帧选择面板/命令卡编排
     （1403 条逐段转录＝沿留）。
  4. FUN_6f364d50 123B 拾取形（vt 承载；坐标→容器查询→命中支/未命中支
     slot23 虚调）＋负结论 mov [reg+0x190],reg disp32 全 .text 零。
- 验证结果（实际输出）：探针 `evidence/parsers/probe_e0333_cmdbar_ev3.py`
  53/53 PASS，--write 双跑＋--check 复跑同哈希
  `c60bc499c58aaab0a0d643932b983e8c8a2b38c49361c18bac4a9136995fa44c`。自检红
  两轮全自身钉值缺陷逐笔真字节修正。全量未跑（多窗口令）；纯取证零 crates。
- 未决项（沿留移交 R425 起）：①装配驱动终裁（总控 1403 条逐段＋0x361a00
  handler 带逐函数语义＋触发时机）②网格布局 FUN_6f0bb0f0(3,4) 形参序与锚面
  四常数语义③FUN_6f364d50 edi 类身份与 [esi+0x178] 域④[btn+0x190] 背针写方
  ⑤R421 沿留③④/'Agho' 特例/R423 沿留②原样接转。
- 工作件：`.local/battle-cmdband-ev/`（recon11/blob 构造件）不入仓。
