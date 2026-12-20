# 任务记录：RENDER-HST2ST-EV（render 台账 R273·纯取证零码）

窗口身份：ZCode 派工体系窗（GLM-5.3-Flash），调度轮询派出，任务书基点 40363401a。开工对账＝fetch 后 HEAD==origin/main==7ad216e9d（调度基点之后两笔 {2f730e8fb battle R616、7ad216e9d battle R618} 全 battle 域异档零交集）＝本面未被任何窗消费（四地址/三 eh 桩/三 FuncInfo 全库 grep 零在档·R268 注记五十三仅钉引用级）＝按面执行。

## 目标

R268 节沿留移交④「E8 两站宿主域窗」兑现：把 0x6f165800 的 E8 恰 2 站 {0x6f15ab55/0x6f15afec} 的宿主归容定谳（双站宿主 own-body extent＋序言＋caller 谱＋站内偏移归容·host_of/host_contain 双通道＋指令边界验证·R264 HOST920 先例形），并把 R268 宿主候选启发式 0x6f15aac3/0x6f15af93 定谳或证伪如实登记。

## 证据 ID 与资源/REA 依赖

- 消费既档（引用即闭零重证）：E-0291 注记五十三（R268 BAND4-EV·census 站窗/候选 PIN）、注记五十七（R270 0x6f15ac40 extent·查体 0x6f164140·断开辅助 0x6f1604a0·标签 0x6f9636dc·Storm!#401 0x6f120628）、注记五十八（R271 无缝零垫先例）、注记四十八（R264 host_of/host_contain 先例形）、注记五十（V717 边界勘正先例）；e0278（0x6f771234 __CxxFrameHandler3 thunk·0x6f771125 __security_check_cookie）；e0341（0x6f166ba0 IOCP/OsTcp.cpp 投递头段引用级）；0x6fb6a774 GS cookie 既档；R266 槽窗既钉两槽。
- 新登记（本窗）：e0291 增补取证注记五十九＋render 台账 R273＋tr-render 前沿 R273 行＋可写刀挂条＋E-0291 行增补列尾 token「；HST2ST（R273）」。
- 零新 REA job（查库先行空洞成立后本窗执行）；Game.dll sha256 e04d1716…0c3a 动前实跑一致（探针 G0 机读）。

## 实现范围（取证落档不落码）

- **候选勘正定谳**：R268 候选 0x6f15aac3/0x6f15af93 非函数边界证伪（pre-wall cc run=0＋cand−3 恰 55 8b ec＝SEH 帧起点 6aff 形态学近似·V717 勘正同谱）；候选 extent walk 尾与 R268 PIN 逐位 join＝体尾读法有效仅起点差 3B。真界＝0x6f15aac0/0x6f15af90 定谳（55/8b/ec 序言＋全 SEQ 无缝延伸＋指令边界验证）。
- **宿主 A 0x6f15aac0**：own-body 全 SEQ 210B/72 条 ret0x20_cc sha 8fa945e7…e63f8；thiscall 8 栈参 SEH+GS 帧；init5 0x6f15b0d0（130B/37 extent 新钉）；vt 写 [esi]=0x6f963918＋[esi+0x630]=1；**IAT [0x6f94e2f0]＝KERNEL32!CreateIoCompletionPort（机读解名·IOCP 关联臂定谳）**；败臂 0x6f1604a0；站 0x6f15ab55 偏 0x95 call 0x6f165800；查体 0x6f164140；断开臂 0x6f162280+0x6f166220；汇合 0x6f160040；ret 0x20 双出口。
- **宿主 B 0x6f15af90**：166B/59 条 ret0x1c_cc sha 390e674b…ed28；7 栈参；vt 0x6f963960；站 0x6f15afec 偏 0x5c；查体后 eax==0→0x6f1604a0（ecx=esi 单参形·与 A 机械差如实）/eax!=0→0x6f162280 单参形；零 IAT 调＝非 IOCP 构造臂。
- **容器 0x6f166ba0**：own-body 全 SEQ 219B/68 条 ret0x18_cc sha 0de9cb23…4258f＝OsTcp 连接对象构造分派双臂体（门 cmp [esi+0x618],0→臂1 alloc 0x650→站 0x6f166c13 偏 0x73 call 宿主 A（8 参）／臂2 alloc 0x630→站 0x6f166c64 偏 0xc4 call 宿主 B（7 参））；e0341 引用级就此 own-body 落档。
- **caller 谱/SEH/vt/边界链**：宿主 E8 各恰 1 站即容器·E9/dw 0；容器 E8 恰 3 站 {0x6f15f3f6/0x6f15f434/0x6f1664bb}；三 eh 桩同构 7 条（FuncInfo magic 0x19930522 .rdata×3·e0278 join×2）；vt 双表 8 槽机读（共享槽 {2/4/8}·B 槽 6/7＝R266 槽窗 join）；边界链→0x6f15ac40 pre4 0400cccc＝R270 join 逐位；双胞胎对 0x6f15aba0/abd0 同 sha。

## 挂刀决定（任务书条款兑现）

tr-render 可写刀行尾挂「OsTcp 连接构造分派双宿主域转录刀（可取）」条目：范围＝三体 thiscall 原语逐句转录模型层（vt 域词/IOCP 接线/容器三站上游＝UNPROVEN 显式 Pending 承载）；验收入口＝probe_render_hst2st_ev.py PIN 逐位＋套件形同 audio_notifup_e0291。沿留⑦两 callee（0x6f166220/0x6f160040）extent 未钉＝写码窗以替身承载。

## 未决项（沿留移交 R274 起·注记五十九清单为准）

①容器三站宿主归容域窗；②init5 own-body 逐句（extent 已钉）；③边界链四件逐句（extent 已钉）；④次体候选 0x6f15b040/0x6f15b160/0x6f166c80；⑤vt 表形域窗＋类归属；⑥宿主 A prev 体（无缝前体 walk-through 未归容）；⑦断开臂 callee {0x6f166220/0x6f160040} own-body；⑧容器 [esi+0x618] 旗域写方；⑨运行期接线他机；⑩R268/R270/R271 沿留清单承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_render_hst2st_ev.py：**SELF-CHECK: 197/197 PASS·SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希：摘要 sha256 2ddf1d74faa93bbdd85dd97658c9485646b8ca5d0958fa949853d803c56101de（5190B 纯 LF）；探针文件 sha256 2233a8a25b11fe9f360b7016f70eae2af0063f0fe43df08f4f61eaa23435d9e2（40722B）。
- 生成期检查侧红三笔（host/container PIN 漏 seq 键×2、R270 pre4 join 读位差）全 builder 侧，机器读数零改动；vt 槽位摘要初稿手算地址错一处＝机读对拍改机读值后重产。
- evidence_index_format：EVIDENCE.md 触及，提交后实跑（见提交后记录）。
- 全量未跑（多窗口令）。

## 对账与避让

开工 fetch HEAD==origin/main==7ad216e9d；班中基点前移零笔（提交前复核）；台账末节现读第271轮＝R272 系＝姊妹窗 RENDER-BAND12-EV 在产＝本刀自 R273 起顺延；「第273轮」/「取证注记五十九」/HST2ST 四处零占用；盘面他窗在途件（band12/neigh7 两对新件 ??·sdbhost20 系 M·audio-hitcc M·q2sub 残留）零触碰零卷入；crates 零触碰；零 War3.exe 启动/attach/运行期探针/视觉判读；工作件留 .local/render-hst2st-ev-r272/ 不入仓。
