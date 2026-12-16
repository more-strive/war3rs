# BATTLE-CMDBAR-EV6 任务记录（battle 台账 R427·P4 sink 体＋P5 脏计数对）

- 身份：war3rs 对局线取证窗（纯取证零码；零桥 capstone；GLM-5.3-Flash）。
- 目标：R426 沿留①②（P4 sink 体/FUN_6f363400＋P5 四面板）。
- 开工对账：fetch 后 HEAD 187cb2c3（班中 AUDIO-R1TAIL-EV audio 域零交集·
  基底自 R426 a6ad098c 重钉）；台账末节 R426＝取号 R427 零撞号。Game.dll
  e04d1716…0c3a 探针 S0 断言一致。零 REA job（零桥通道）、零 War3.exe
  启动/attach、零运行期探针、零视觉判读。
- 结论（详见 e0333.md 增补 CMD-BAR-EV6）：①FUN_6f363400 139B＝有序状态表
  插入（容量体 FUN_6f364ef0/二分比较器 FUN_6f364f80/24B 条目/ret 0x18）＝
  sink 全局对象 {+0xc 基/+0x14 锚/+0x18 容量/+0x1c 计数}；②sink 站谱
  0x6fbe64fc 10 站/0x6fbe64dc 12 站全落总控+析构带；③FUN_6f8db570＝sink
  族析构薄桩带（0x6fbe642c..64fc 连续带·E-0333 EV6 ③ join）；④P5＝
  [CGameUI+0x288] 面板脏计数 inc/dec 对＋四域函数；⑤装配驱动链闭合候选＝
  选中/拾取→总控→P4→sink 表插入→脏计数→UI 帧消费（帧侧消费体＝沿留）。
- 验证：探针 probe_e0333_cmdbar_ev6.py 30/30 PASS，--write 双跑＋--check
  复跑同哈希 5ed9ae16cd7f7e3f515e4fb0a4b68a45c1b302b32edd7396e17ce213ed0fe7fe。
  自检红三轮全自身钉值缺陷（hex 长度=n×2 纪律 9 笔/桩 jmp rel/SEH 四址）
  逐笔修正。全量未跑（多窗口令）；纯取证零 crates。
- 未决项（R428 起）：①[CGameUI+0x288] 脏计数帧侧消费体＝装配链最后一环
  （R411⑤ 终裁面）②sink 表 24B 条目语义与三 sink 业务名③比较器全形
  ④四域函数逐句⑤R424②③④/Agho 特例/R421③④ 原样接转。
- 工作件：.local/battle-cmdband-ev/（recon13/blob 构造件）不入仓。
