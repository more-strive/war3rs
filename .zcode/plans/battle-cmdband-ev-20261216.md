# BATTLE-CMDBAND-EV 任务记录（battle 台账 R421·按钮覆写带取证窗）

- 身份：war3rs 对局线取证窗（纯取证零码；零桥 capstone 通道；GLM-5.3-Flash）。
- 目标：清 R411（OPENING-CAMERA-EV）未决⑤「命令卡按钮的真实提交来源」首层＋
  E-0262 沿留②（CCommandBar vt 基）推进——DOTA_STATUS §3「点选酒馆→命令卡」
  明确缺口与 8ddfbf57 任务档「按钮列表数据源待定位」的取证半面。
- 开工对账：主目录工作树（无 worktree）。fetch 后 HEAD b66b1e89（班中
  RENDER-TAIL4 收口注记·render 域·与本窗零交集）；battle 台账末节现读 R420
  （本会话前刀 OPENING-CAM-W）＝取号 R421 零撞号。`Game.dll`
  `e04d1716…0c3a` 探针内置断言一致。共享桥 driver 不在跑＝零桥 capstone
  通道（近期窗惯例）；零 REA job、零 War3.exe 启动/attach、零运行期探针、
  零视觉判读。
- 证据 ID / 依赖（查库先行命中即引，零新 E-ID）：E-0333 ⑤（按钮覆写带
  callers census＋CCommandButton slot23/24 在档锚）、E-0262 事实⑤＋沿留②
  （CInfoPanelGroup/CCommandBar TD·vt 基未闭）、E-0193 事实A/E（UI 工厂表＋
  CGameUI ctor 直建清单·CCommandBar=+0xf2）、E-0256（CTrainableButton 生产
  按钮）、R411 未决⑤。空洞（库内零体级）＝按钮族 slot23/24 全类谱、两 helper
  体、驱动调用侧——本窗零桥补全。
- 取证范围与结论（详见 e0333.md 增补 CMD-BAND-EV）：
  1. 两 helper 体级：FUN_6f34f820 131B＝[this+0x1c8] 子对象惰建（分配序
     tag 0x18ee/模板 0x6f98c4f8/0x180→0x6f120628→ctor FUN_6f384770）；
     FUN_6f34f8b0 179B＝[this+0x1cc] 惰建（tag 0x18f6/0x188→ctor
     FUN_6f384d50(ctx=[esi+0x428])→FUN_6f0bd8a0＝bd960 锚面族邻体 join）。
  2. 带体谱 [0x6f3a2160,0x6f3a2a50) 13 体＋E8 caller 全 .text 零指向带内＝
     虚表派发定谳。
  3. slot23/24 归槽 9 类全谱（RTTI 名链）：CBuffIndicator/CTrainableButton/
     CCommandButton/CHeroBarButton（继承对）/CHeroLevelBar/CIconCover/
     CReplayButton/CResourceCover/CTimeCover（s34/35）——CCommandButton 两表
     与 E-0333 ⑤ 在档锚逐值互证；CTimeCover 57 槽表＝CFrame 57 槽锚对合。
     带定性＝按钮族 Update/内容刷新虚方法带。
  4. FUN_6f3655d0 总控站谱＋band 非总控直调非总控内虚调负＝刷新链在总控外。
  5. 负结论三件：UI 带 slot23/24 形站恰 3（宿主类沿留）；CCommandBar TD/CBCD
     imm32 全 .text 零引用（工厂按名消费形）；CGameUI ctor 内四 Bar disp 零站。
  6. 驱动站候选族：FUN_6f3d7740（句柄门→FUN_6f044150 解析→call [edx+0x5c]）
     ＋0x6f3e9766 同形＝句柄→对象→slot23 虚调形。
- 验证结果（实际输出）：探针 `evidence/parsers/probe_e0333_cmdband_ev.py`
  90/90 PASS，`--write` 双跑＋`--check` 复跑同哈希
  `8a99f8ffc9b10fdcd04f450571ab6f7ad89c0b47d4ba7a4371013249ec77ca12`；摘要
  `evidence/summaries/e0333-cmdband-ev.txt` 纯 LF。自检红三轮全自身钉值缺陷
  （hex 长度/站址偏移/rel 误写/COL 范围界/UI 带负结论改写——capstone 线性扫
  脱轨→字节扫描权威）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
  全量未跑（多窗口令）；纯取证零 crates（cargo 门不适用）。
- 未决项（沿留移交 R422 起）：①驱动站终裁（候选族解析对象类身份/门
  [esi+0x74·0x78] 语义/触发时机）②CCommandBar vt 基与构造链（工厂按名
  消费形→FUN_6f34f2c0 查表→ctor→vt 装载）③两 helper 子对象类身份与 ctor 体
  ④余表槽基互证＋'Agho'（0x4167686f）能力数据→按钮面＝酒馆特例⑤R420 沿留
  移交原样接转。
- 工作件：`.local/battle-cmdband-ev/`（recon1–5/输出/blob 构造件）不入仓。
