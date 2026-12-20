# 任务记录：RENDER-LEASEDEEP-EV（render 台账 R248·纯取证零码·租约域锁面与提交通道纵深）

- **日期窗**：2026-12-20（ZCode 派工体系窗·GLM-5.3-Flash·render 线取证窗）
- **目标**：render 台账 R247 节沿留移交①–⑤取证闭合（E-0291·租约域锁面窗①②＋分派族域窗③＋提交通道域窗④＋对象面域窗⑤）；⑥vt[0] 运行期接线＝运行期域不自取承原样。

## 证据 ID 与资源依赖

- 主档：docs/evidence/e0291.md（本笔落「取证注记二十一」·AUDIO-HITCC-EV 轮 94 先落库占二十＝注记号改挂二十一·先落库保号先例）
- 既档 join（引用即闭，零重证）：R245 读方谱/entry 布局/自索引写法（e0291 注记十七）；R247⑦过期扫描对全 SEQ＋双单元宿主集＋OsLock.cpp:0x31b 处置域（注记十九）；R247③④⑤⑧分派靶/serializer 靶/62 站谱（注记十九）；e0210 增补（0x6f04e0b0＝dword 写变体）；e0213 S7（写族五变体·流对象十体同构·头字节）；e0092 未决④（FUN_6f2f2d80→0x6f156530 收尾）；e0214（FUN_6f2f2830 wrapper 开/关档）；e0341 ev31-a（FUN_6f84f7a0 落盘体）＋ev39（0x6f7b8200/0x6f7b8230 体级）
- 目标二进制：testdata/WarcraftIIIFrozenThrone/Game.dll sha256 e04d1716…0c3a（动前实跑一致）
- 零新 REA job（查库先行全地址 grep＋业务名既有档命中·空洞全部本窗零桥 capstone＋PE 直读执行）

## 实现范围（取证闭合清单）

- **①锁域读方站宿主归容五站全闭**＋旗站七站顺带；**勘正候选两形**（PRO_BACK 白名单盲区·lesson 216 第四形态：0x6f157e32＝`57 8b f9` 体内伪入口·真序言 `53 56 57` 三 push 形；0x6f157f36 宿主＝`b9` mov ecx,imm32 起头无序言形）
- **②锁域窗② own-body 全 SEQ**：处置体对（53B/22 孪生·[entry+8] 清零域·断言串 'entry has bad next'）＋OsLock 宿主六件（850/900 孪生·h700 体嵌 B 单元＝A/B 互嵌形·h850＝A 单元表 entry 写入体）＋init 对（76B/19 孪生·自索引写环）＋处置宿主五件（两对孪生＋aa0）＝扫描对 A 调处置 A/B 调处置 B 配对闭合＋链走查对＋转发垫对＋IAT 垫
- **③分派族 11 件 own-body＋caller 宿主谱 100% 归容闭合**（none 站四件回扫 cc 墙定谳·0x6f2f2d80＝e0092 既档 join）
- **④serializer 五形 own-body＋F5 五对映射逐位闭合＋794a60 62 站宿主面＝61 宿主网格（锚 0x6f7988b0·首距 0xE0 余距全 0xD0）＋独立 0x6f7b7410＝R247⑧口径坐实**＋0x6f04e0b0 业务名既档引用即闭＋own-body 精化
- **⑤对象面三体 own-body＋caller 宿主谱**（0x6f7b8230＝e0341 ev39 join·NetProvider 族宿主域）

## 未决项（沿留移交 R249·按需域窗）

①垫转发真域 0x6f1581a0/0x6f1581b0/0x6f157f90/0x6f157740 own-body（本窗 aux 带界）②宿主 0x6f1587e0 与 init caller 宿主域 0x6f157440/460/4a0 own-body ③链头 0x6fbe2094 站谱宿主面 ④E-0092 域 0x6f2f2f10 own-body（e0092 未决④余件）⑤分派族低频宿主 own-body ⑥NetProvider 族对象面宿主域 own-body（e0341 域窗）⑦vt[0] 虚回调目标与运行期接线（R246③④承原样·运行期他机）

## 验证结果（实跑读数）

- 新探针 evidence/parsers/probe_render_leasedeep_ev.py：**660/660 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 a9c4ee88b0fa5bd92b063d0cdfb928e83d38f38eb6fbb3352027e3b59ec31bd0（摘要 evidence/summaries/render-leasedeep-ev.txt 16522B 纯 LF·探针 106213B）
- 在库探针开工验收：probe_render_q2lease_ev.py --check SAME 9000cd23cee956ae·q2lease_ev2 --check SAME b3d3ab8400732264（245/245）·q2lease_ev3 --check SAME 2a5ff0c8cf7328b9（608/608）
- 生成期自检红 15 笔全检查侧（站址手抄偏三笔 h850 tick/arg0/arg1＋h700 三站手推偏＝gen_probe 机读为准改检查侧；init_callers1 站 0x6f157470 真宿主勘正 0x6f157460〔0x6f157440 extent 止于 0x6f157458〕；列表类型两笔；串尾 \n 一笔；gate 站口径两笔；join 类型笔误等）＝机器读数为准改检查侧零 PIN 值改动
- evidence_index_format：受保护 swap 跑法（备份→swap 本窗 EVIDENCE blob→跑→恢复→sha256 对拍）＝**6 passed 0 failed**，恢复对拍 IDENTICAL
- 全量未跑〔多窗口令〕

## 对账与账目

- 开工 fetch HEAD==origin/main==c7e818c8b；**班中基点前移一笔 08832dfa1**（AUDIO-HITCC-EV 续棒 audio 轮 94＝e0291「取证注记二十」被其占号＋E-0291 行增补列尾 token＝同档第二窗先落库·行级异列零重叠；落库前现读终基重建 blob·显式 --base）
- 台账末节现读第247轮＝取 R248（「第248轮」零占用·「取证注记二十一」零命中·件名谱 leasedeep ls-files 零占用）
- 盘面他窗在途件（sdbhost20 两 M＝render 他窗·q2sub tail ??＝死窗残留只读）零触碰零卷入；crates/ 零触碰
- 账目＝docs/evidence/e0291.md（注记二十一·BLOBFILE 纯 LF 尾追加·显式 --base）＋.zcode/plans/worldrender-parity-ledger.md（R248 节·同款）＋docs/tracks/tr-render.md（前沿 R248 置顶·1:1 前插·未触区恒等断言）＋docs/EVIDENCE.md（E-0291 行增补列早段瘦身两笔迁详情档＋尾 token「；锁面纵深（12-20 R248）」·格 152≤160·段最长 28≤50·CR 397 守恒·恰一行差）＋两新件（PATH=blobfile 等号形）＋本任务记录（工作树形）
- 工作件留 .local/leasedeep-ev-r248/（recon1-4·gen_probe·gen_probe2·pin_block·probe·四 blob）不入仓
- 红线自查：零 War3.exe 启动/attach/运行期探针·零视觉判读·零 unicorn/执行台（护栏 FreeVirtualMemory≈41.4GB PASS）·零新 REA job·执行 Git 前 sentinel --fix·window_stage commit
