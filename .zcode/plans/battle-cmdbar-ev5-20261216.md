# BATTLE-CMDBAR-EV5 任务记录（battle 台账 R426·总控分相位骨架＋P4 段第一刀）

- 身份：war3rs 对局线取证窗（纯取证零码；零桥 capstone；GLM-5.3-Flash）。
- 目标：R425 沿留①（总控 1403 条逐段·第一刀）——DOTA_STATUS §3 命令卡缺口续刀。
- 开工对账：fetch 后 HEAD bfbda30e（R425 前刀·origin 同点）；台账末节 R425＝
  取号 R426 零撞号。Game.dll e04d1716…0c3a 探针 S0 断言一致。零 REA job
  （零桥通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- 结论（详见 e0333.md 增补 CMD-BAR-EV5）：总控体 [0x6f3655d0,0x6f366a54)
  5252B/1403 条·尾 ret 0x14（5 栈参）；七相位 call 站谱 100 站（P1 头段含
  玩家槽 FUN_6f1c3330 与地形采样 FUN_6f76fab0〔CAM-EV3 ⑤ join〕）；P4
  [0x6f36616a,0x6f366440)＝引用计数 agent 获取×3＋全局 UI 状态槽写入（sink
  0x6fbe64fc/0x6fbe64dc·24B 结构·FUN_6f363400）＋gs 雾旗读＋FUN_6f30e9a0 门；
  自递归站 0x6f366a3d 站址钉（R425 恰 1 复钉）。
- 验证：探针 probe_e0333_cmdbar_ev5.py 21/21 PASS，--write 双跑＋--check 复跑
  同哈希 3cd316c6efe7be32edc7ec29be025d67cac5ca231315bd6e384e66cf7d9ae437。
  自检红三轮全自身钉值缺陷逐笔修正。全量未跑（多窗口令）；纯取证零 crates。
- 未决项（R427 起）：①总控 P1-P3/P5-P7 逐段②P4 sink 业务名与 FUN_6f363400 体
  ③装配驱动主问（R411 未决⑤）④R424②③④/Agho 特例/R421③④ 原样接转。
- 工作件：.local/battle-cmdband-ev/（recon13/blob 构造件）不入仓。
