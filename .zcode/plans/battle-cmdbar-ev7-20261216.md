# BATTLE-CMDBAR-EV7 任务记录（battle 台账 R428·脏计数消费体＝装配链终段闭合）

- 身份：war3rs 对局线取证窗（纯取证零码；零桥 capstone；GLM-5.3-Flash）。
- 目标：R427 沿留①（[CGameUI+0x288] 脏计数帧侧消费体＝装配链最后一环）。
- 开工对账：fetch 后 HEAD ce9703ca（R427 前刀·origin 同点）；台账末节 R427＝
  取号 R428 零撞号。Game.dll e04d1716…0c3a 探针 S0 断言一致。零 REA job
  （零桥通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- 结论（详见 e0333.md 增补 CMD-BAR-EV7）：①脏计数三原语（is_dirty
  FUN_6f359fe0 12B/全局包装 FUN_6f359ff0/raw inc FUN_6f359bc0）；②帧侧消费体
  ＝FUN_6f359ff0 callers 恰 4 站全落能力更新域（FUN_6f4a12b0/6f4af640/
  6f528cb0/6f570190）＝能力/按钮 Update 轮询 is_dirty→重算；③FUN_6f35a010
  共享重算触发器（17 callers 全落 0x6f3d-0x6f67）＝**装配驱动链终段闭合＝
  R411 未决⑤ 主问驱动链五环全钉**。
- 验证：探针 probe_e0333_cmdbar_ev7.py 17/17 PASS，--write 双跑＋--check 复跑
  同哈希 edc0c5e4d809b2e704393042071fb3be3dc7cb1b9e7a32490f21b3296cce1cb6。
  自检红三轮全自身钉值缺陷（xor 33/31 编码×2·ternary 残句·n×2 纪律）逐笔
  修正。全量未跑（多窗口令）；纯取证零 crates。
- 未决项（R429 起）：①四消费体体级逐句（按钮内容写边）②FUN_6f35a010 体
  ③sink 表 24B 条目语义（R427②）④比较器全形⑤R424②③④/Agho 特例/
  R421③④ 原样接转。R411 未决⑤ 主问闭合。
- 工作件：.local/battle-cmdband-ev/（recon14/blob 构造件）不入仓。
