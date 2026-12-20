# 任务记录：RENDER-BAND12-EV（render 台账 R272·取证窗·GLM-5.3-Flash·2026-12-20）

## 目标

R265 节沿留移交③兑现＝体带 [0x6f165250,0x6f165660) 12 件候选体逐件 extent＋序言识别＋边界 cc 链机械钉（同构族带归并如实登记）；重点＝323B cc_wall 未闭合体 0x6f165460（120 条·R264 沿留③谱系）全 SEQ＋census 三通道＋IAT 槽谱。纯取证零码：零新 REA job、零桥 capstone＋PE 直读、零 War3.exe 启动/attach、零运行期探针、零视觉判读、零 crates。

## 证据 ID 与 join 依赖

- 本面证据档：docs/evidence/e0291.md 取证注记六十一（本刀新登记）。
- join 基准（全部自在档探针 ast 提取期望值·live 复验零漂移）：
  - R265 注记五十（RENDER-V717-EV·3fbc174f6）＝函数A [0x6f165660,0x6f165700) 160B/61 条 sha f9992fb6…＋函数B [0x6f165700,0x6f165793) 147B/43 条 sha 6ded414c…（probe_render_v717_ev.py·PIN_A/PIN_B/PIN_JOIN_920/PIN_ST_723）。
  - R266 注记五十二（RENDER-V7A0-EV·45527e388）＝PIN_MAIN 0x6f1657a0 81B/31 条 sha 06aab8db…＋槽窗 16 槽（probe_render_v7a0_ev.py·PIN_SLOT_WIN）。
  - R268 注记五十三（RENDER-BAND4-EV·6ce7a20eb）＝PIN_MAIN 0x6f165800 174B/77 条 sha 9cfc2ef9…＋stub 三件 b70/bb0/c40＋三表 5 槽行＋stub 双表组（probe_render_band4_ev.py）。
  - R264 注记四十八（RENDER-HOST920-EV·82481918e）＝0x6f15f920 51B/16 条 sha 536f875d…＋ST723 站窗。
- 0x6f165460 空洞成立＝全库仅 R264 站窗谱系＋R265 沿留③清单行（「323B cc_wall 未闭合体 0x6f165460·120 条」）在档＝extent/逐句/census/IAT 全零在档＝本刀执行。

## 资源/REA 依赖

- Game.dll（testdata/WarcraftIIIFrozenThrone/）sha256 e04d1716…0c3a 动前实跑一致。
- 本机 SysWOW64 ws2_32.dll 静态导出表（序号名辅助定性·机读非运行期·R265 先例）。
- 零 REA job（查库先行既档引用即闭）。

## 实现范围（落档不落码）

- **canonical 带布局**（规则＝在档 v717 body_walk 同谱）＝带 0x410B 内 canonical extent 19 件逐件 start/end/size/insns/form/sha/pre_cc/post_cc 机读表；带 Front＝0x6f165250 首字节 55·back_cc 1·prev_tail6 e55dc20400cc；带 Tail＝0x6f165660 函数A pre cc11＝R265 join。
- **12 件候选体（R265 枚举谱系）落位＋族归并**：①29B thiscall 四域清零原语 x3 {0x6f165370/390/3b0}（370/390 同 sha 3bb31ef9…·3b0 单字节 imm 差 off 0x18 0→7＝[ecx+0x10]=7 变体·**R265「同 sha 族」读法收窄如实登记＝2 同＋1 变体**）；②37B thiscall 双参对齐运算原语 x3 {0x6f1653d0/400/430}（紧邻 30B 主臂＋7B 零余臂合 extent·同 sha 7c85db43…）；③3B stub ret8 x5 {0x6f1655b0–5f0}（同 sha 1d108946…·步进 0x10）；④323B cc_wall 未闭合体 0x6f165460。
- **主面 0x6f165460**＝[0x6f165460,0x6f1655a3) 323B/120 条 cc_wall sha 0361067e…（R264/R265 读数逐项恒等逐位复钉）＋两处 ret8_nocc 子界 {0x6f165512/0x6f16559e}＋120 条全 SEQ＋机械解（chunk1 thiscall 双参 WS2_32!#18 select 包装臂·魔数 0x431bde83 ÷1000 超时域/chunk2 fd_set 三组遍历臂·步进 0x41·0x104＝FD_SETSIZE 64 形·[ebx+0x32c/0x334] 表查·call [eax] slot0 间接分发/chunk3 共享续块·域语义不猜）。
- **census 三通道**＝0x6f165460 E8 恰 4 站 {0x6f15e5e7/0x6f162be1/0x6f1660dd/0x6f167244}＋E9 0＋dw 0＋站窗逐站机读＋宿主候选启发式四件非定谳；十二件 census 全表＝29B/37B 全零＋3B 五件 dw 通道（5b0→0x34 步进三连槽新表组＋五件单槽表位·5b0 槽 0x6f963804∈R266 槽窗 join）。
- **IAT 槽谱**＝ff15 恰 1 槽 0x6f94e940＝WS2_32.dll!#18（select·SysWOW64 导出表机读）＋R265/R268 既钉序号名 join＋间接通道 call [eax] 沿留。
- 带内清单外七件（68B x3 容量增长包装/26B/6B/33B/37B 630）机械 extent 登记不展开。

## 未决项（沿留移交·R273 起）

①.rdata 函数指针表形域窗（0x34 步进三连槽组＋3B 五件单槽表位并入 R265/R266/R268 ①清单·表头/RTTI/类名另刀）②0x6f165460 域语义深读（[ebx+0x32c]/[ebx+0x334] 表域写方＋call [eax] slot0 分发运行期归属＝他机）③E8 四站宿主域窗（候选非定谳·逐句另刀）④带内清单外七件 own-body 逐句⑤29B/37B 原语族消费面归容⑥R268 清单①②④＋R267/R269/R271 沿留余项承原样。

## 验证结果（实际输出）

- 新探针 evidence/parsers/probe_render_band12_ev.py **106/106 SELF-CHECK ALL PASS**＝--write 双跑＋裸跑 check 复跑同哈希 sha256 11aadc7601e9c0707d714a4597c3a3c1ebf73c375d61a7351b5b2384de8ea461（摘要 evidence/summaries/render-band12-ev.txt 6867B 纯 LF·探针 sha256 07022bae6fbe4f672bfadc8ed48149bfcc76a72620aba956daf787d2d47ff120 55139B）。
- PIN=builder .local/render-band12-ev-r272/（recon→recon2→facts2.json→gen_probe 自 Game.dll 机械读数注入零手抄·join 常量自 R265/R266/R268 在档探针 ast 提取）＝生成期检查侧红六笔（eval 双转义层/eval 超长行弃用改直落字面量/layout sha8 键名/SEQ 注注键缺/INDIRECT 含 IAT 行/census ctx 未富化）全 builder 侧＝机器读数零改动。
- 纯取证零码：无 cargo 行为面；docs/EVIDENCE.md 触及加跑 evidence_index_format（结果见提交笔）；全量未跑〔多窗口令〕。

## 对账与让号

- 开工 fetch HEAD==1876eb024（调度签发基点 82cc8661d 后 audio 两笔已先落）；班中基点前移多笔 {40363401a（render R271·注记五十八）→2f730e8fb（battle R616）→7ad216e9d（battle R618）→fb626a8cc（render R273·注记五十九·其节明记本窗 sess_924b01e1 占 R272 互认）→82993a2a（audio 轮 114·注记六十）→581923c7（NEIGH7 勘正笔）→044e3325（NEIGH7 收班笔·纯任务记录）}＝与本面零行为交集＝共享档 blob 自落位前一刻 HEAD blob 现读重建·显式 --base〔形态⑰⑱〕。
- **注记号让号三次改取六十一**＝五十八（R271）→五十九（R273·HST2ST 先落库保号·互认本窗 R272）→六十（audio 轮 114）＝六十一零占用。R272 落库序在 R273 后＝台账乱序落库先例同谱。
- 件名谱＝精确件名 probe_render_band12_ev.py／render-band12-ev.txt 零占用（band12 子串与旧族 q2band4/band4 甄别排除）。
- 盘面他窗在途件零触碰零卷入；crates 零触碰；sentinel clean。
