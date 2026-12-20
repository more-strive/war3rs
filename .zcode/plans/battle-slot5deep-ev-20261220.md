# BATTLE-SLOT5DEEP-EV 任务记录（battle 台账 R593·2026-12-20·纯取证零码窗）

## 目标

任务书面任务面「battle 台账 R591 节沿留移交③④⑤（slot5 注册序/9d8c 时机、CUnitSet ctor、fire 观察者对）」经对账定谳为**转写偏差第三例**（同 R589/R591 家族）：三条描述为 R105 时代旧面，R591（BATTLE-INPUTEV5，35bb49869）本刀已闭并载「R105 沿留①–⑤全线清账」。真身任务面＝R591 节沿留移交清单③④⑤（姊妹窗 BATTLE-ABILACT-EV R592 谱领同清单①②）：

- ③观察者挂接站 record+4/+0x10 写站（FUN_6f356480/302160/303fb0/30ed20 上溯＝会话构造族）
- ④CUnitSet 全布局读站域
- ⑤302460/30c410 表项驱动通道

## 证据 ID 与资源/REA 依赖

- 主档：docs/evidence/e0335.md（INPUT 线全档＋本窗增补 SLOT5DEEP-EV 节）；上游既档引用即闭：e0231:185（0x6f3551a0 帧键装卸注册/注销对）/e0231:455（CNetData ctor 表内 eh_vector＋2×CNetObserver）/e0231:477（观察者链全链贯通定谳）/e0338（注册包装 30ed20 记录寻址既档）/e0250:324（事实 S 泵观察者对粒度）/e0335 EV2/EV3（注册体/走查体/slot5 三形状既档）/E-0262 等。
- 零新 REA job（空洞三面以零桥 capstone＋PE 直读闭）；Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a 动前实跑一致。

## 实现范围（纯取证零码·零 crates）

- **③挂接站闭**＝FUN_6f3020b0 148B/49 体内**内联构造对**（站 0x6f3020e4/0x6f3020f3→call 0x6f055c90 23B/5）＝record+4/+0x10 子对象 vt＝**基模式类 0x6f95651c**（非 CallbackObserver——勘正候选登记：CallbackObserver=3119c0 堆上包装节点；两 vt slot2/4/5 三槽同函数＝EV3 体系共用）；深度域构造期预置（inc 站 0x6f30212a/0x6f30212f）；外部安装站零；fire 终端 0x6f30ada0 61B/25 全 SEQ 纯读形。
- **③上溯闭**＝会话构造族全链机读：boot 0x6f0280e0（948B 零 E8 caller）→0x6f30e540→0x6f30fb20/0x6f2ff190→0x6f3011e0 863B/140→eh_vector→0x6f302160→0x6f3020b0；注册包装 0x6f30ed20 53B/21 记录寻址式（slot·0x304+8→0x6f3119c0）caller 恰 25 站 22 宿主；0x6f356480 1133B/262 caller 恰 2。
- **④闭**＝CUnitSet vt 四槽全 SEQ（0x6f209240/0x6f26fb60/0x6f2748e0/0x6f271890）＋drain 两体（0x6f2717f0/0x6f22e580）＝布局 {+0 vt/+4 drain 基址槽/+8,+0xc 双链头对/+0x10 计数三站}＋节点形 {编码 next/prev·+8 TRefCnt 载荷·tag 0x6fb88774}＋disp≤0x10 读站目录五体 133 站。
- **⑤负定谳**＝0x6f302460/0x6f30c410 E8/E9=0＋全节区 imm32 dword=0＝零静态引用＝R591「表项驱动沿留」翻案为负（勘正候选：编译器残余未引用发射体）；0x6f055c90 caller 恰 319 站（net 域五站全谱）；vt 三表形态（连排 6 槽两表＋0x6f95651c 表尾浮点域）。

## 未决项（沿留移交 R594 起·按需域窗）

①fire 终端 0x6f30ada0 caller 逐宿主语义（谱面 172 站/170 宿主在摘要）②30ed20 host=None 2 站归容（0x6f25397e/0x6f28506f）③0x6f3119c0 own-body 全 SEQ（extent 未钉）④CUnitSet 节点载荷域业务名⑤0x6f356480 1133B 逐句⑥[vt+0x378]＝e0310 U-S7 维持⑦运行期件＝R585 UNPROVEN②③承原样（他机）。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_e0335_slot5deep_ev.py：`--write` 第一跑 **40 PASS / 0 FAIL**；`--write` 第二跑 **40 PASS / 0 FAIL**；`--check` 复跑 **41 PASS / 0 FAIL**（摘要哈希对拍恒等）。摘要 evidence/summaries/e0335-slot5deep-ev.txt 落盘 sha256 da3cded0b690e3d9c9731dd8d0e603d91670500dff9e437cf51465af240cefc3（双跑同哈希）；探针 sha256 12e867dc6a0791cdc2ee5e247d3b784dcd0fcfb3fd11525a1031cd0c57899bae 76688B。
- evidence_index_format（触及 docs/EVIDENCE.md·受保护 swap 跑法＝备份→swap→跑→恢复→sha256 对拍 IDENTICAL）：**6 passed 0 failed**（test result: ok. 6 passed; 0 failed; 0 ignored; exit=0）。
- **全量未跑（多窗口令）**。零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 unicorn/执行台。
- 对账与基点：开工 fetch HEAD==origin/main==fa98aae62；班中基点前移三笔（4a20ab773/7ea2f64f6 menu R525＋a4d19ba7e render R252，与本面零行为交集）；落库基＝a4d19ba7e，四共享档 blob 自终基现读重建。盘面 e0335.md M 经字节实证＝陈旧检出（HEAD blob 恰差尾 20 行已落库内容·零他窗编辑）＝落库后 cp blob 回工作树顺带修复。

## 账目

docs/evidence/e0335.md（增补 SLOT5DEEP-EV 节·BLOBFILE 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R593 节·同款）＋docs/tracks/tr-battle.md（前沿 R593 置顶·动态锚第一条前沿行〔已落码行〕1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0335 行增补列尾 token「；SLOT5DEEP-EV：挂接站内联＋读站域＋判零（12-20）」＝格 120→153≤160·单段 32≤50·CR 总数 397 守恒·恰一行差恰一格差）＋evidence/parsers/probe_e0335_slot5deep_ev.py＋evidence/summaries/e0335-slot5deep-ev.txt（两新件 PATH=blobfile 等号形）＋本任务记录（工作树形）。工作件留 .local/battle-slot5deep-ev-r593/（recon1-3·build_probe·probe_template·build_blobs·blob×4·msg·日志）不入仓。
