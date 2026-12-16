# BATTLE-CMDBAR-EV4 任务记录（battle 台账 R425·R424 定性修正＋总控触发时机面）

- 身份：war3rs 对局线取证窗（纯取证零码；零桥 capstone 通道；GLM-5.3-Flash）。
- 目标：R424 沿留①③（装配驱动终裁/FUN_6f364d50 类身份）——开工即得 R424 ③
  定性作废修正＋触发时机定谳面。
- 开工对账：fetch 后 HEAD 9ce8bae3（R424 本会话前刀·origin 同点）；台账末节
  R424＝取号 R425 零撞号。`Game.dll` `e04d1716…0c3a` 探针 S0 断言一致。零
  REA job（零桥通道）、零 War3.exe 启动/attach、零运行期探针、零视觉判读。
- 取证范围与结论（详见 e0333.md 增补 CMD-BAR-EV4）：
  1. R424 ③「命令 handler 带」定性作废＝FUN_6f361a00 57B round-up-to-
     power-of-2 工具函数（头 20B/域外臂 11B/ret 4 全钉；band 12 同构头 8B＋
     FUN_6f361d00 628B 异形）＝0x40 步距族＝pow2 对齐工具族（总控 14 站＝
     容量/步距计算消费）。
  2. 总控 FUN_6f3655d0 E8 caller 全 .text 恰 1＝自递归（零外部直调）；
     FUN_6f366950 E8 callers 恰 10 站全谱落对局 UI/拾取域带＝总控＝拾取/拖选
     路径按需刷新候选（R424「每帧编排体」修正）；「唯一调用方」接边形式＝
     勘误候选登记不翻原文。
- 验证结果（实际输出）：探针 `evidence/parsers/probe_e0333_cmdbar_ev4.py`
  28/28 PASS，--write 双跑＋--check 复跑同哈希
  `6d03f7500c8ff7d4f69609af414a095cfd648d3cbdc327e04b53ab13b1f5fee1`。自检红
  一轮（同构头 6B→8B）逐笔修正。全量未跑（多窗口令）；纯取证零 crates。
- 未决项（沿留移交 R426 起）：①装配驱动主问＝总控 1403 条逐段转录＝专窗批
  （R411 未决⑤）②总控调用接边形式勘误候选③R424 沿留②③④/FUN_6f364d50 类
  身份/'Agho' 特例/R421③④ 原样接转。
- 工作件：`.local/battle-cmdband-ev/`（recon12/blob 构造件）不入仓。
