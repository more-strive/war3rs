# RENDER-HOST920-EV 任务记录（render 台账 R264·纯取证零码）

- 日期：2026-12-20
- 身份：render 线取证窗（ZCode 派工体系·GLM-5.3-Flash）
- 调度基点：HEAD=4f04618f2（RENDER-TWINPAIR-EV R263 落库）＝开工 fetch 后 origin/main 相同

## 目标

render 台账 R263 节沿留移交①兑现＝0x6f15f920 own-body 体级逐句展开（extent/CFG/语义形 R263 窗已钉＝[0x6f15f920,0x6f15f953) 51B/16 条 ret4_cc sha 536f875d…c70f；本窗＝16 条指令逐句 SEQ 机械钉＋census 三通道复核 join）。落档 e0291 取证注记四十八（让号核查：四十七被 R263 TWINPAIR 占·四十八零占用）。

不取（R263 沿留移交②③④⑤归他刀/承原样）：②0x6f164590 四站宿主域窗深读（BNCS 域另刀）、③22B 同构族 7 件＋3B stub 3 件＋b80/bc0/c40/c50 四件（另刀）、④0x6f165723 宿主归容（另刀）、⑤R262 沿留①②⑤⑥⑦⑧（BattleNet/OsTcp 域窗与运行期他机件）。

## 证据 ID 与依赖

- E-0291（docs/evidence/e0291.md）：取证注记四十七 TWINPAIR-EV 节（R263·4f04618f2 落档）＝0x6f164590 own-body 全 SEQ＋尾调靶 0x6f15f920 extent/CFG 两块/census E8×2 {0x6f16459d∈0x6f164590 本面/0x6f165723∈宿主沿留域窗}＋E9 0＋dw 0。
- R262 5112331a2（HOST640-EV）：0x6f164640 宿主。
- R261 c7ec9ea69（OCC390-EV）：0x6f160390 宿主逐句·OsTcp 链。
- e0341 EV6/L406「取 sockaddr 16B」站级读法差勘注（R263 已落·本窗 join）。
- R263 builder 工作件复用：.local/render-twinpair-ev-r263/（recon.py PE 直读＋capstone 配方）。
- Game.dll sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a（动前实跑一致）。

## 资源/REA 依赖

零新 REA job（零桥 capstone＋PE 直读默认通道）；R263 探针既有 census 数据 join。

## 未决项（开工时）

- 0x6f15f920 own-body 16 条逐句 SEQ 未在档（extent/CFG 形已钉）＝本窗执行面。
- 0x6f165723 站宿主归容＝R264 起沿留④（本窗只复核 census 站址通道，不做宿主 own-body）。

## 班中对账更新

- 开工 fetch HEAD==origin/main==4f04618f2（调度基点）；班中基点前移两笔 {c3ede83c2（BATTLE-TAILJUMP-EV battle R608·EVIDENCE.md E-0335 行与本面 E-0291 行异行零冲突）→47d78ea22（MENU-FRONTDEEP-EV menu R537 对账销案笔·零共享证据档触碰）}＝与本面零行为交集；四档共享 blob 自落位前一刻 HEAD blob（47d78ea22）现读重建·显式 --base〔形态⑰⑱〕。
- 台账末节现读第263轮＝取 R264＝「第264轮」零占用；「取证注记四十八」零占用；件名谱 host920 零占用。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致；盘面他窗在途件（sdbhost20 系 M/audio-hitcc M/render-sdbhost20 M/q2sub 残留）零触碰零卷入。

## 实现范围

- recon.py：PE 直读 Game.dll（probe_e0324 通道）→ body_walk(0x6f15f920) 16 条逐句 SEQ＋census E8/E9/dw 三通道＋双站窗（0x6f16459d 容器 0x6f164590 off 0xd＝R263 join；0x6f165723 宿主候选 0x6f165717 124B ret8_cc 快照）＋0x6f164590 own-body 四重恒等 join 复钉→facts.json。
- gen_probe.py：生成 evidence/parsers/probe_render_host920_ev.py（38 项断言全机读 PIN 注入零手抄）。
- build_blobs.py：四节文本＋四 blob（e0291 注记四十八尾追加／台账第264轮节／tr-render R264 前沿行前插／EVIDENCE.md E-0291 行 cell6 瘦身＋尾 token）＋断言（格 147→155≤160·段 [33,14,48,26,14,13] 全≤50·CR 守恒 397·恰一行差·前插删行还原）。
- 沿留移交①就此闭合（16 条逐句＋census 三通道＋双站窗落档不落码）；R263 沿留②③④⑤承原样不取。

## 验证结果

- 探针 evidence/parsers/probe_render_host920_ev.py：**38/38 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 a21ac8696f3c2433f56fc392f1e368104d71895e8cffa175500cbbd525348212（摘要 2366B 纯 LF；探针 sha256 b0a887be25bb3eda0b684a24b29d8212acdb1a57ea73e631e0e53920b79913f8 14811B）。
- build_blobs.py 双跑同字节数同基（确定性）；机读数据零手抄（facts.json→模板插值）。
- docs/EVIDENCE.md 触及＝加跑 cargo test --workspace --test evidence_index_format＝**6 passed 0 failed** exit 0（提交后 blob 已回灌工作树、工作树==HEAD 对拍六件全 SAME 后跑）。
- 全量未跑（多窗口令）。
