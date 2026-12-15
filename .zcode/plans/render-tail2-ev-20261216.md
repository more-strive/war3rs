# RENDER-TAIL2-EV 任务记录（render·worldrender 台账 R114·2026-12-16）

## 目标

消费 render 线沿留＝`docs/evidence/e0302.md` 未决 14「精灵路宿主矩阵的生产体（两张精灵绘制体的栈矩阵）未执行；只钉指令」（第 112 轮未决增量「14 维持」·R113 沿留⑥ 接转）。判定未决 14 静态+执行台可取（两全量体生产段入口→宿主站仅约 28 条指令·旁支少·执行台可行），以零桥 capstone 钉值＋uc_emu32/unicorn 真字节执行台闭合；顺带补钉精灵四体族（CSpriteMini_/CSpriteUber_ × 全量/轻量）与 FUN_6f12f7e0 caller 全谱。纯取证零码。

## 证据 ID

- 主档：E-0302（本窗增补＝事实㊱–㊳＋未决 114 增量：14 闭）。
- 命中即引（零重证）：E-0302 第 62 轮事实㉗㉘㉙㉚、第 112 轮增补（c280/cdd0 事件带裁定）、E-0279 EV3 执行级、E-0313 沿留归型句。

## 资源/REA 依赖

- 零 REA job（桥冷＝零桥通道）：capstone 5.0.7 站级钉＋E8 全图普查＋evidence/parsers/uc_emu32.py 执行台（unicorn 2.1.4·经 probe_e0303_flipbook_emu→probe_e0302_sampler_emu 装载链）。
- 目标二进制：Game.dll sha256 `e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a`／War3.exe `487622df…5e0f2`（开工 sha256sum 实跑双符·探针逐跑断言同值）。
- 内存护栏：跑前 commit 余量 30.6GB 实测（≥10GB 令）；单进程五次 Machine 顺序跑；FUN_6f18f030 空子表即返＝无未知循环界链。

## 实现范围（纯取证零码）

1. 调用全谱：FUN_6f12f3b0 E8 恰 3 站（事实㉙ 独立复证）；FUN_6f12f7e0 E8 恰 5 站＝带渲染 1＋精灵家族 4（事实㉚ caller 清单精化·勘误候选登记）；FUN_6f137170 E8 恰 5 站；FUN_6f1ab240 E8 10 站（余 8 站沿留）。
2. 四体族 RTTI：CSpriteMini_（vt 0x6f9646f4·COL 0x6fa743b0）slot3/4＝FUN_6f1820c0/FUN_6f1825e0；CSpriteUber_（vt 0x6f9647bc·COL 0x6fa7445c）slot3/4＝FUN_6f182300/FUN_6f1826c0；每体恰 2 dword＝主虚表＋副虚表成对（全量@N·轻量@N+4）。
3. 生产段执行闭合：两全量体真字节跑（替身只落旁支）＝FUN_6f12f3b0 实收 {9×3×3, 3×位置} 位级栈矩阵；FUN_6f12f0a0 带基＝行×[精灵+0x94/0xe8] 平移不动＋栈参 (尺度,&eye,&target)（轨 #7/#8 链闭）；FUN_6f12f7e0 实收裸矩阵；arg=0.0 反例门闭＝|栈arg|≥2^-22 执行级定谳；副作用 [精灵+0x28]|=0x200000；返回 eax=FUN_6f139ae0 结果回读。
4. 辅助体全形：FUN_6f137170 27 条（9 拷贝＋平移三清）；FUN_6f1ab240 34 条（三组行乘·平移不动）。
5. 轻量两体：生产＋FUN_6f12f7e0 直达；零全量宿主/提交（负钉＋执行级零命中）。
6. Uber 全量尾支 FUN_6f12f4c0（[edi+0x74]≥0 门·站 0x6f182580）替身零触＝沿留；布局注记＝Uber [+0x74] 门与 Mini 面 3×3 区 [+0x64,+0x88) 域互斥（种植碰撞实证）。

## 未决项

- e0302 未决 12 维持（运行期真档采样值与原版同相位像素对拍＝运行期他机）；第 61 轮 9–11 原样沿留（9 归对局线）。
- 新沿留（R115 起）：①FUN_6f12f4c0 事件/声效提交体语义②FUN_6f137170 站 0x6f76c877 宿主③FUN_6f1ab240 余 8 站④副虚表类归属（0x6f9648dc/0x6f964864 邻域无 COL）⑤+0x64..+0x87 域互斥字段域语义（对象域窗）。
- R113 沿留①–⑤与 R112 沿留②⑤ 原样接转。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_render_tail2_ev.py`：`--write` **91/91 PASS**＋`--check` **92/92 PASS**（含 summary_hash）双跑同哈希 sha256 `3134840a0c06b57deb4c1cbed79126f235f050623742de7f9cd70546d581f3ef`；摘要 `evidence/summaries/render-tail2-ev.txt`（65 行·纯 LF·CR=0）。
- 自检红四轮 19 笔全自身钉值缺陷（规整文本空格剥离族／copy33 序对索引错位／rowscale 条数手数 31≠34／操作数侧取反／+0xc0 种植 +10 偏移族／capstone 位移渲染 disp<10 十进制·disp=0 无段／种植字段碰撞 +0x64 面踩 [+0x74]）逐笔真字节修正＝「自检红先核自己钉值」先例续证。
- 纯取证零 crates（cargo 门不适用）；evidence_index_format 未跑＝EVIDENCE.md/TRACKS.md 索引 token 零触碰；**全量未跑（多窗口令）**。

## 开工对账与账号

- 前身窗 RENDER-TAIL-EV（sess_b7787344·任务书判死）＝ListSessions+ReadSession 核：死在开工段（4 条 assistant 消息·零提交·盘面无其残件）＝本窗安全接棒。
- 班中撞号处置：开工 HEAD `6b35c159`；班中三窗先落 2cb4fc3e（SPRITE-UNLOAD-EV＝**R113 落库**＝让号改取 R114·其沿留⑥ 明示接转本面）＋a74f163a/7b7c7178（e0281 域）；再落 b5164e27（BATTLE-TAIL2-EV battle 台账）＝与本窗三共享档零交集。
- 四条在途 M 档（e0264/worldrender 台账/audio 台账/tr-audio）经 `git diff --ignore-cr-at-eol` 判归属＝已落库窗陈旧基残留，按「BLOBFILE 后工作树按检出形回写」先例 `git checkout origin/main --` 同步后 ff 至 7b7c7178；其余 M/未跟踪件零触碰。

## 文件面

- 新件：`evidence/parsers/probe_render_tail2_ev.py`、`evidence/summaries/render-tail2-ev.txt`、本记录。
- 共享档（BLOBFILE 自 HEAD blob 纯 LF·显式 --base）：`docs/evidence/e0302.md`（增补节尾追加）、`.zcode/plans/worldrender-parity-ledger.md`（R114 节尾追加）、`docs/tracks/tr-render.md`（前沿行第 114 轮置顶·第 113 轮降前序·1:1 行内替换行数守恒）。
- 工作件留 `.local/render-tail2-ev/` 不入仓（反汇编调试脚本/blob 中间件）；`EVIDENCE.md`/`TRACKS.md` 索引 token 零触碰；`crates/` 零触碰。
