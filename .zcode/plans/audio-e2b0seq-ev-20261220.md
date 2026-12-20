# 任务记录：AUDIO-E2B0SEQ-EV（audio 台账轮 123·纯取证零码）

## 目标

轮 121 节沿留移交②兑现＝终收 callee 出站靶 **0x6f1ae2b0 own-body 逐句取证**（零桥 capstone＋PE 直读·零新 REA job·零 crates）。注记六十九 S6「新钉 extent 登记不展开」→本窗展开：extent 复钉双既档 join＋全 SEQ 27 条＋机械解＋census 三通道＋站窗 before/after＋prev_insn＋臂域表既档 join＋调用侧全局槽对机读＋前邻带/后邻体 extent 级。沿留归域不自取（轮 121 沿留①③④⑤⑥⑦、轮 120 沿留承原样、姊妹轮 122 面 11 体禁取）。

## 证据 ID 与资源依赖

- 主锚：`docs/evidence/e0291.md` 取证注记六十九（30967a996·S6 extent 登记 63B/27 ret_cc1 pre_cc9 sha 6bb8bd13…＋i8 站 0x6f1a77a3＋尾 ret 8 c20800）＋注记六十四（S1 0x6f109f90 既档）＋注记七十（姊妹轮 122·班中落库）＋注记七十一（RENDER-BANDHOST-EV R281·班中落库＝占本窗调度预期号→让号）。
- 既档引用（零重证）：`docs/evidence/e0267.md` L163＋`evidence/summaries/e0267b-region-static.txt` L11（0x6f1ae2b0＝摘链角色）；`docs/evidence/e0250.md` L1390（正/负域表 {+0x40,+0x48}/{+0x20,+0x44,+0x4c}·bit31=句柄域符号位·FUN_6f1ae1c0 体级）；`docs/evidence/e0231.md` L1168（0x6fbe40a8＝双域句柄表解析全局新钉）/L1806（序号补配体 +0x50/+0x54）/L1842（FUN_6f1ae240＝空闲链游标自动分配原语）/L537/L1476（0x6f0fa210 访问器）；`docs/evidence/e0278.md` L1286（0x6fbe40a4＝拥有者槽 4 写站）；`docs/evidence/e0219.md` L209（DAT_6fbe40a4 rol3 哈希链）。
- 探针 PIN 链：`evidence/parsers/probe_audio_final7790_ev.py`（OUTCAL/BODY 模块级 import 复用零手抄）←neigh7←…←pooldeep←regchain2（load_pe＋IDX 索引）。
- 目标二进制：`testdata/WarcraftIIIFrozenThrone/Game.dll` sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）。
- 零新 REA job（查库先行＝空洞成立本窗执行；零 War3.exe 启动/attach/运行期探针；零视觉判读；零 unicorn/执行台）。

## 实现范围（落档面）

1. `evidence/parsers/probe_audio_e2b0seq_ev.py`（新件·28700 字符）＝96 检查：S0 基线＋S1 extent 双既档 join＋S2 27 条 SEQ＋机械解断言＋S3 census/站窗/宿主 extent＋S4 调用侧机读＋全局槽对＋域表 join＋勘正＋S5 前邻带/后邻体＋S6 节区。PIN=builder `.local/audio-e2b0seq-ev-r123/`（recon.py→recon2.py→facts.json→gen_probe.py 自 Game.dll 机械读数注入零手抄；probe_template.py 模板）。
2. `evidence/summaries/audio-e2b0seq-ev.txt`（新件·8645B 纯 LF）＝探针 --write 确定性摘要。
3. `docs/evidence/e0291.md`＝**取证注记七十二**（BLOBFILE 自 HEAD blob（641709c4e）纯 LF 尾追加·显式 --base；blob 720936→733109 sha 70c987aa74bcb464…）。
4. `.zcode/plans/audio-asset-ledger.md`＝轮 123 节（同款尾追加；570353→577781 sha f7f58df5ccc85d2f…）。
5. `docs/tracks/tr-audio.md`＝前沿轮 123 置顶（动态锚第一条前沿行〔轮 122 行〕1:1 前插·行数 26→27·未触区逐行字节恒等断言内置；sha 7c5214685d58d226…）。
6. `docs/EVIDENCE.md`＝E-0291 行增补列（行级字节替换·恰一行差恰一格差·CR 守恒 397；seg1 去「（轮 114/115）」指针（承载＝注记六十/六十一/六十二/六十三节头）＋seg2 拆两段并入本窗 token「FINAL7790＋BAND11＋E2B0SEQ（121–123）」＝格 152→156≤160·段 [28/31/33/46/14] 全≤50；blob sha 45df10e2bb056995…）。

## 机械读数主面（详见 e0291 取证注记七十二）

- extent：[0x6f1ae2b0,0x6f1ae2ef) 63B/27 ret_cc1 pre_cc9 post_cc1 sha 6bb8bd13…＝注记六十九 S6 逐位恒等＋final7790 OUTCAL live join；masked sha 1d9274a1…（新钉）；head8 558bec8b550885d2／tail6 00005dc20800。
- 机械解：thiscall 双栈参（ecx=句柄表对象·[ebp+8]=arg1·[ebp+0xc]=arg2·ret 8）＝经典 ebp 帧＝arg1 符号门 test/jns 双臂五参转发 0x6f1ae2f0＝臂 A（负）lea 集 {0x4c,0x44,0x20}＋and edx,0x7fffffff 符号位屏蔽／臂 B（非负）lea 集 {0x48,0x40}＋push this＝**e0250 L1390 域表 join 两全中**＝双臂同靶＝后邻体兼转发靶。
- census：E8=2 {0x6f0fa26c∈0x6f0fa240 74B/22 新登记 extent＋角色 e0267b L11 释放镜像 join／0x6f1a77a3∈0x6f1a7790 注记六十九 S1 live join}／E9=0/dw=0＝jcc/rel 第二通道零＝双通道负证。
- 全局槽对：{0x6fbe40a8,0x6fbe40a4} 姊妹双槽（.data 零填充尾区 raw_backed=False）＝e0231 L1168 双域句柄表／e0278 L1286 拥有者槽既档 join。
- **勘正登记两处**：注记六十九查库先行段「出站 callee 0x6f1ae2b0／全局槽 0x6fbe40a8 全库零在档＝本窗新登记」与库内既档相抵（e0267b L11＋e0267.md L163＋e0231.md L1168）＝本窗十六进制边界 grep 实测登记；dw 槽 0x6f95276c 断言复核成立（全库仅注记六十九自引三件）。
- 前邻带/后邻体 extent 级：0x6f1ae1c0 128B/52（e0250 L1390 join）／0x6f1ae240 103B/42（e0231 L1842 join）／0x6f1ae2f0 42B/17（全库零在档新登记）＝墙链三段闭合。

## 验证结果

- 探针 `probe_audio_e2b0seq_ev.py` **96/96 SELF-CHECK ALL PASS**＝--write 双跑（WRITE-NEW→REWRITE-SAME）＋--check 复跑同哈希 sha256 **97e742d43a87b8b42d719a4cf77a28733cb0ffc68716ea0f8846c4a2eaa5bb31**。生成期检查侧红四笔全检查侧（lea op_str 形/i8 行元组列表对拍/gslot off_in_sec 串形/转发靶 0x 前缀＝探针比对式修），机器读数零改动。
- `evidence_index_format` 隔离树实跑：见下节回填。
- 全量未跑〔多窗口令〕。

## 对账与取号

- 开工 fetch HEAD==origin/main==30967a996（调度基点一致）；班中基点前移四笔 {953ae16dd（BIG4SEQ battle R622）→fc8297169（DOMAINW battle R623）→9fbffa18db（姊妹 NOTIFBAND11 audio 轮 122·本地叠顶未推＝随本窗 push 带远〔CARRY 先例〕）→641709c4e（BANDHOST render R281·已推）}＝与本面零行为交集＝blob 自 641709c4e HEAD blob 现读重建·显式 --base。
- 取号：台账末节现读轮 122＝取轮 123（四处零占用）；注记号现读最大七十一＝**让号两连改取七十二**（调度预期七十被姊妹轮 122 先落库保号＋七十一被 RENDER-BANDHOST-EV R281 先落库保号〔㊱ 同谱〕＝七十二零占用现读核）＝件名谱 e2b0seq 零占用。
- sentinel clean＝盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/q2sub 残留）零触碰零卷入＝crates 零触碰＝Game.dll sha 动前一致。

## 未决项（沿留移交·轮 124 起·按需域窗）

1. arg1/arg2/key 与域表槽转发语义＝句柄域窗沿留（本刀只钉机读形＋e0250/e0231 域表既档 join）。
2. 后邻体兼转发靶 0x6f1ae2f0 own-body 逐句（extent 本刀已钉·登记不展开·全库零在档新登记）。
3. 宿主 0x6f0fa240 own-body 逐句（extent 本刀已钉·角色 e0267b L11 既档）。
4. 槽 0x6fbe40a8/0x6fbe40a4 读方写方全谱＝域窗沿留（e0231/e0278 既档局部）。
5. 运行期（ecx 装载通道/虚调）＝他机承原样。
6. 注记六十九沿留③④⑤⑥⑦承原样＋姊妹轮 122 沿留①–⑦承原样。

## 隔离树 evidence_index_format 实跑（回填）

**6 passed 0 failed 0 ignored**（git -c core.autocrlf=false archive HEAD 641709c4e 选路径隔离树〔Cargo.toml/Cargo.lock/crates/docs/evidence/.zcode〕＋本窗四 blob overlay＋探针/摘要两新件·独立 CARGO_TARGET_DIR·TMP 指向项目子目录·跑后 overlay 四档 sha256 对拍 blob 构造值 IDENTICAL：e0291 70c987aa74bcb464…／ledger f7f58df5ccc85d2f…／tr-audio 7c5214685d58d226…／EVIDENCE 45df10e2bb056995…；测试行序/标题/单段/整格/链接五类全绿）。
