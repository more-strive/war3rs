# 任务记录：RENDER-LEASETASK-W2（render 台账 R247·纯取证零码·租约域续深二·2026-12-20）

## 目标

消费 render 台账 R246 节沿留移交①（R245 沿留①–⑤承原样清单）＋R246 新增②（臂3 冲刷对 0x6f7bc660/0x6f7b9e80 own-body）＝租约域续深二取证窗：逐体 own-body 全 SEQ＋caller 谱＋语义归判，>1KB 大体拆段（本批最大 474B 无需拆段）；零桥 capstone＋PE 直读；零新 REA job（查库先行，四件命中既档＝引用即闭）。

## 证据 ID 与依赖

- 主档：docs/evidence/e0291.md 取证注记十四（R244）/十五（R245）/消费注记六（R246）＝租约域基线；本窗落取证注记十九。
- 既档引用互证（查库命中＝零重证）：e0341 ev39（0x6f7afb30 体级 95b＋E8 恰 4 站表）＝afb30/8200/8230 引用即闭；e0117/e0231（0x6f155860＝sleep）引用即闭；e0341 ev6 s7（0x6f154d30＝GetTickCount thunk 勘误二）引用即闭；e0325＋e0341 ev30（0x6f04ea40 bytes 原语 REA 批反编译）＝壳形精化非空洞；e0319 g8（0x6f04de90 67b/24 全转录）引用即闭＋sha 复核互证；e0214 slots[12]＝vt 12 槽逐位 join；e0219（0x6f04df40 ret 0xc 桩）join。
- 零 REA job（查库先行循环零空洞投递）；Game.dll sha256 e04d1716…0c3a 动前实跑一致。

## 实现范围（十面全闭合）

①ctx 查找对＝0x6f7afb90 148B own-body（ae980 四 case 臂·caller E8 恰 4 站·解锁槽双 idx{0,1} 形）＝afb30/afb90 查找对机读成形＋四件既档引用互证；②注册对＝0x6f7bbec0 72B 卸载叶（not-ecx 取反惯式族新实例）＋0x6f7b0870 273B 第三槽登记体（双锁域＋[+0x54] 双链头插·与 8880 域形互证异构）；③ae980 分派族四件（9f70/a0b0/a140/81d0）＋通知面六靶机读精化（81d0 type7→0x6f79b980 207B 第六同族成员·R245 五靶叙述历史节不回改）；④F5 五胞胎（全 207B/62 ret_cc1·SEH×5·serializer×5·slot3 七参装配→794a60→slot1 释放）＋0x6f7b0300 16B [ecx+0x410] 域写站；⑤filter 子链五件（aefe0/af3c0〔e0341『bncs 文件传输连服』extent join〕/af570/af4b0/af500＝装配族五站＋续段站列读法精化）；⑥臂3 冲刷对 own-body（bc660 72B 双域选择回池体＋9e80 59B b9d50 提交壳）＝**双宿主成对站恰隔 8B**（census delta==8 断言）＋dtor 前置 584c0（CAS 族第三实例）；⑦过期扫描对全 SEQ（d90/e30 各 147B/56 全等孪生）＝尾段新钉 OsLock.cpp:0x31b 处置域（CDebugLock 裸 ret 调试桩·格式串 '%s(%u) : CDebugLock:%08x'）＋宿主集双单元对称；⑧7410 链三体（78f4e0 序列化/04ea40 9B 转发 thunk→04e350 255B blob 真体/794a60 62 站共享提交）；⑨vt 六槽体（df40 桩/de90 引用即闭/dee0·2c20 恒零存根/def0 Storm!#405/eda0 'delete' deleting-dtor）；⑩下游五体（9d600 op0x51/30a0 op0x4b 帧构造姊妹·885770 Warden 编排·bb250 元素环·93d0 AUTH_CHECK_CDKEY 扩容）。

## 未决项（沿留 R248 起·按需域窗）

锁域读方站宿主归容（承原样·锁域窗）；过期扫描处置体 158220/260 与 OsLock 宿主六件 own-body（锁域窗）；0x6f156xxx 装配族六件＋bcb30/bcb50/af5a0/bd670/154970 own-body（分派族域窗）；serializer 五形 own-body＋0xD0 步长模板壳族 56 站宿主面（提交通道域窗）；0x6f04e0b0 业务名＋0x6f164xxx 对象面族 own-body；vt[0] 虚回调目标与运行期接线（R246③④承原样·运行期他机）。

## 验证结果（实际输出）

- 新探针 evidence/parsers/probe_render_q2lease_ev3.py **608/608 SELF-CHECK ALL PASS**（--write 双跑＋--check 复跑同哈希 sha256 2a5ff0c8cf7328b913f48588ea178d35e4ecaa16d2dd62a71db1ca67daa2d117·摘要 render-q2lease-ev3.txt 20899B 纯 LF·探针 106488B·PIN=builder 自 Game.dll 机械读数注入零手抄）。
- 在库探针回归对拍：probe_render_q2lease_ev.py --check **CHECK SAME sha256 9000cd23cee956ae**＋probe_render_q2lease_ev2.py --check **CHECK SAME sha256 b3d3ab8400732264**（245/245）。
- 生成期自检红 10 笔全检查侧（CENSUS_KEY 误用标签表两笔＋seq needle 管道分隔格式七笔＋摘要 stray 」一笔）——机器读数为准改检查侧零钉值改动。
- evidence_index_format：EVIDENCE.md 行改动后实跑（受保护 swap 跑法视盘面在途 M 而定）＝见下「收班验证」。
- **全量未跑（多窗口令）**。

## 对账与账目

- 开工 fetch HEAD==origin/main==5f0412bb9＝调度基点一致；**班中基点前移五笔** {66aa09d63（BATTLE-GRPWIRE-EV R584）→2ae1409ee（BATTLE-CAMFOLLOW-W R585）→3ef5fb247（MENU-E0341SEQ-EV R520）→173ed8a92（MENU-ARMWAIT-W R521）→cb4336931（BATTLE-CASTDIFF-EV R586）}＝逐笔与本面（e0291 租约域节/render 台账/tr-render/E-0291 行）零行为交集·落库前现读终基重建 blob·显式 --base。
- 台账末节现读第246轮＝取 R247（「第247轮」零占用）＝「取证注记十九」零占用＝件名谱 q2lease_ev3 ls-files 零占用。
- 盘面他窗在途件（sdbhost20 两 M＝render 他窗·audio-hitcc M＋hitcc3 ??＝AUDIO-HITCC-EV·q2sub tail ??＝死窗残留只读）零触碰零卷入＝e0291.md 同档异列（AUDIO-HITCC-EV 声域节与本窗租约域节）双方 BLOBFILE 显式 --base·落库前重 fetch 换基。
- 零 War3.exe 启动/attach/运行期探针 零视觉判读 零 unicorn/执行台；sentinel clean。
- 账目＝docs/evidence/e0291.md（取证注记十九·BLOBFILE 纯 LF 尾追加）＋.zcode/plans/worldrender-parity-ledger.md（R247 节·同款）＋docs/tracks/tr-render.md（前沿 R247 置顶·动态锚第一条前沿行 1:1 前插·未触区字节恒等断言内置）＋docs/EVIDENCE.md（E-0291 行增补列早段瘦身迁详情档〔『农场拆卸链消费（12-20 R242）；』删＝承载=消费注记五（R242）节头在档〕＋尾 token「；租约续深二（12-20 R247）」＝格 147≤160·CR 397 守恒·恰一行差恰一格差断言）＋evidence/parsers/probe_render_q2lease_ev3.py＋evidence/summaries/render-q2lease-ev3.txt 两新件（PATH=blobfile 等号形）＋本记录（工作树形）＝工作件留 .local/render-leasetask-w2-r247/（recon1-3·dump1-2·gen_probe·probe_template·build_blobs·blob 缓存）不入仓。

## 收班验证（实际读数回填）

- 主刀提交＝**8a5f331a1275**（python -I scripts/window_stage.py commit -F msg.txt --base cb43369311d29＝PATH=BLOBFILE 等号形×4 共享档＋2 新件·工作树形×1 记录·files changed=7）＝提交后六件 sha256 回读逐位对合（e0291 7338bf77…/ledger 3e093601…/tr-render 3b1d94e1…/EVIDENCE 9de1132b…/探针 49bd425c…/摘要 2a5ff0c8…）＝blob 回写工作树（SKIP-WORKTREE-SYNC 两笔＝BLOBFILE 不回写工作树的既档形态·cp 恢复零损）。
- evidence_index_format＝**6 passed; 0 failed**（EVIDENCE.md 盘面无他窗在途 M＝直跑·非 swap 形；输出「列内容_开发增补整格上限/单段上限/标题/行序/链接/格式」全 ok）。
- push＝代理路 TLS eof 八连败后**直连换路成功**（cb4336931..8a5f331a1 main -> main·既档 war3rs-git-proxy-tls-direct-push 配方）＝origin/main==HEAD==8a5f331a12757b。
- 全量未跑（多窗口令）＝如上如实注明。
