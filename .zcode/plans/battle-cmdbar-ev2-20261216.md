# BATTLE-CMDBAR-EV2 任务记录（battle 台账 R423·CCommandBar vt 基＋构造链＋slot41 带翻转）

- 身份：war3rs 对局线取证窗（纯取证零码；零桥 capstone 通道；GLM-5.3-Flash）。
- 目标：清 R421（CMD-BAND-EV）沿留①②——驱动站候选定性终裁＋CCommandBar vt 基
  与构造链（E-0262 沿留②）。DOTA_STATUS §3「点选酒馆→命令卡」缺口的取证续刀。
- 开工对账：主目录工作树。fetch 后 HEAD 60121ae6；开工实读台账末节 R421 初取
  R422＝pull 后 R422 已被 BATTLE-NEXT-EV 保号（R409 命令错误面·与本窗零交集）
  ＝按「先落库保号、后到让号」改取 R423。`Game.dll` `e04d1716…0c3a` 探针 S0
  断言一致。零 REA job（零桥通道）、零 War3.exe 启动/attach、零运行期探针、
  零视觉判读。
- 证据 ID / 依赖（查库先行命中即引，零新 E-ID）：R421 增补 CMD-BAND-EV 全谱、
  E-0262 事实⑤＋沿留②（CCommandBar TD 0x6fb8e188·BCD 0x6fa876a8/d4）、
  E-0209（CCommandButton [2] 析构对注记）。空洞＝CCommandBar vt 基、构造链、
  slot41 全类谱——本窗零桥补全。
- 取证范围与结论（详见 e0333.md 增补 CMD-BAR-EV2）：
  1. CCommandBar vt 基 0x6f990030 定谳（TD imm32 恰 2 站＝在档 BCD 链→COL 反索
     →vt-4 站 0x6f99002c；27 槽全谱 CFrame 族·slot2 析构对；PDB 锚
     UI/CCommandBar.cpp @0x6f9900a0 紧邻）＝E-0262 沿留②闭。
  2. 构造链：ctor FUN_6f37fc80 396B（vt 装载站 0x6f37fcc3）唯一 caller＝CGameUI
     ctor 站 0x6f34abfe＝直建非工厂表；第二构造 FUN_6f386800＝slot2 析构对支。
  3. 0x6f3d7xxx 定性翻转＝CAbility 族 slot41 虚方法带（7 表 RTTI 名链；基
     FUN_6f3d7530 528B 状态转换钩；CAbilityButton 覆写＝基＋vt+0x2f4(0) UI
     同步；CAbilityBlightGrowth 覆写＝句柄→call [edx+0x5c] 绑定 UI slot23
     刷新边）——R421「按钮族驱动候选」修正。
  4. slot41 零虚调站（0x6fae8807 落 .rdata 作废＋两步装载形零）＝E8 直调 12 站。
- 验证结果（实际输出）：探针 `evidence/parsers/probe_e0333_cmdbar_ev2.py`
  82/82 PASS，--write 双跑＋--check 复跑同哈希
  `a4ecec97d8761a02e62ade771b557cee6044b5754418d6dc33e5b538ed5f97ff`；摘要
  `evidence/summaries/e0333-cmdbar-ev2.txt` 纯 LF。自检红三轮全自身钉值缺陷
  （PDB 串长 72→96/5B 奇偶/vt 装载站址/COL 范围界/call rel 两笔/disp32 形
  两笔/81 形 7B）逐笔真字节修正。全量未跑（多窗口令）；纯取证零 crates。
- 未决项（沿留移交 R424 起）：①命令卡按钮内容装配链终裁（R411 未决⑤ 主问·
  锚已备：ctor 396B 体未逐〔bar 布局/按钮数组〕＋[button+0x190]=bar 反向按钮
  带偏移未钉＋装配驱动）②slot41 多态入口＝执行级他机③R421 沿留③④原样
  ④R420/R422 沿留原样接转。
- 工作件：`.local/battle-cmdband-ev/`（recon6–10/blob 构造件）不入仓。
