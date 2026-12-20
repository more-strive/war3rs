# RENDER-TWINPAIR-EV 任务记录（render 台账 R263·取证窗·2026-12-20）

## 目标

render 台账 R262 节沿留移交③④兑现＝0x6f165a50/0x6f165bf0 双胞胎 own-body 体级逐句＋0x6f164590 own-body 体级逐句（纯取证零码·零桥 capstone＋PE 直读·零新 REA job·零 War3.exe 启动/attach/运行期探针·零视觉判读·零 unicorn/执行台·零 crates）。

## 对账与班中基点

- 开工 fetch HEAD==origin/main==5c4ffdbb9（调度基点·BATTLE-OVR340-EV R607 已在基内）＝首次 fetch TLS eof 瞬态重试通。
- **班中基点前移两笔**：3e8089f1b（MENU-FRONTGATE3-EV 续棒三·menu R536·tr-glue/e0271 面＝与本面零档案交集）＋audio NOTIFCHAIN3（audio 轮 108·注记四十六·**在途未落库**：工作树 M {e0291.md/EVIDENCE.md/tr-audio.md/audio-asset-ledger.md}＋?? {probe_audio_notifchain3_ev.py/e0291-notifchain3-ev.txt}）＝本窗共享档（e0291.md/EVIDENCE.md）增量等 audio 落库后构造，不卷入其行。
- **注记号让号**：任务书默认顺延号已被同批 audio NOTIFCHAIN3 在途占用（e0291.md 工作树 M 态现读「取证注记四十六」节头在盘）＝本窗让号改取**「取证注记四十七」**（㊱ 让号先例）。
- 台账末节现读第262轮＝取 R263＝「第263轮」台账档零占用（唯一 R263 命中＝R262 节沿留指针文本非节头）＝tr-render 前沿行现读 R262 置顶＝件名谱 twinpair 零占用。

## 查库（命中即引用·空洞才取证）

- **R262 PIN_H**（probe_render_host640_ev.py·仓内 load_pin 直读）：双胞胎 callee_shapes（0x6f165a50 60B ret8_cc/0x6f165bf0 60B ret4_cc）＋siblings.s950（0x6f164590 E8×4）＋caller 容器 0x6f874de3 读数＝全 join。
- **e0341 EV12 事实E12-③**（R225·2026-12-13 落库）：0x6f165bf0 impl 体摘要（自旋锁域 [host+0x38]·InterlockedCompareExchange IAT 0x6f94e1a4·装载写 [ecx+0x40]@0x6f165c22·ret 4）＋0x6f165a10 impl 对件（装载写 [ecx+0x3c]@0x6f165a42）＋0x6f164670 薄壳→call 0x6f165bf0 通道＋rea raw ev33-b batch_decompile 伪码在档（evidence/raw/out-20261213033901-ev33-b-readers-arms-ygr1.json）。
- **R250**（evidence/summaries/render-leasedeep-ev.txt）：0x6f164590 形态级「19B/8 ret_cc13 rets[11, 18]」＋宿主谱 4 站 {0x6f7af3c0/0x6f85a560/0x6f85efb0/0x6f874de0}。
- **R248**（evidence/summaries/render-q2lease-ev3.txt）：0x6f7af3c0 BNCS 连服装配体 232B 宿主既档。
- **e0341 EV6 事实㉛/L406/L489**：0x6f164590 站级归容＝「取 sockaddr 16B」取取器（0x6f863640 常量域·vt+0x30 仿函数比对域）。
- **勘注 R262 查库注记**：R262 节「新址族全部零在档」按本窗现读收窄＝0x6f165bf0/0x6f164590 在 e0341 EV12/EV6 有 impl 摘要/站级在档（R262 窗 grep 未及）＝如实 join 不代修；own-body 全 SEQ 逐句仍为零覆盖空洞＝本窗执行。
- 空洞确认＝三体 own-body 全 SEQ 机械 PIN＋0x6f15f920 尾调靶 extent＋打包区体带布局。

## 资源/REA 依赖

- Game.dll sha256 e04d1716…0c3a 动前实跑一致（testdata\WarcraftIIIFrozenThrone）。
- 零桥通道：capstone＋PE 直读（probe_e0324_doodad_audio_static 的 load_pe/va2off/GAME_DLL_SHA256 复用）。
- 零新 REA job（查库先行命中即闭·空洞零桥覆盖）。

## 实现范围（落档不落码）

1. **0x6f165a50 own-body 全 SEQ**＝[0x6f165a50,0x6f165a8c) 60B/29 条 ret8_cc sha 919c34ba7e468d44e441f3d411a69e8b75941c34f363743d4e28d9bf649fef2a＝fastcall 三参自旋双装载变体（锁域 [host+0x38]→InterlockedCompareExchange 自旋→inc→装载域双写 [ebx+0x3c]=arg1＋[ebx+0x40]=arg2→ret 8）＝EV12 装载原语族双写集大成件·全库新钉。
2. **0x6f165bf0 own-body 全 SEQ**＝[0x6f165bf0,0x6f165c2c) 60B/30 条 ret4_cc sha 705f3d37fe8c337be93f16203ad01fd8fc3e709ce3735074ec7264174b3c5792＝thiscall 单参单装载变体（[ecx+0x40]=arg1·站址 0x6f165c22 EV12 逐位 join）。
3. **同构族 join**＝0x6f165a10 与 0x6f165bf0 地址归一 SEQ 同构（30 行 bytes 逐条相等·唯一差 off 0x32 装载槽操作数 89413c/894140）＝EV12 extent「64B」读法差勘注（机读体界 60B＋尾 cc 4B＝64·站址读数零漂移＝非勘正·原文不回改）。
4. **0x6f164590 own-body 全 SEQ**＝[0x6f164590,0x6f1645a3) 19B/8 条 ret_cc sha 788e660e8b83f68a03debf568e7299fe82a81adfe26070ced4977414016a3d51＝CFG 两块（空值门 push 0x57→Storm.dll!#465 空臂·R262 家族带第三件＋主臂 push edx→尾调 0x6f15f920）＝rets[11,18] R250 逐位 join＝**0x6f15f920＝sockaddr 16B 取取器真体（新登记面·extent 本窗钉）**。
5. census×3＝a50 E8 恰 1 {0x6f164658∈0x6f164640 主臂}＋bf0 E8 恰 1 {0x6f16467d∈0x6f164670 薄壳}＋b90 E8×4（R262 s950/R250 逐位 join）＋各 E9/dw 0。
6. 四站窗消费形（宿主既档 join 零发明）＋16B movdqu sockaddr 装载形（e0341 L406 域 join）＋0x6f8751af 站窗 R262 容器顺连逐位 join。
7. 打包区体带 [0x6f165a10,0x6f165ca9) 17 体＋cc 布局机械钉（22B 同构族 7 件同 sha·3B ret stub 3 件同 sha＝家族带边界·逐件展开沿留）。

## 未决项/沿留（R264 起）

①0x6f15f920 own-body 逐句（extent 本窗已钉）②0x6f164590 四站宿主域窗深读（四宿主既档 extent 承原样）③22B 族 7 件＋3B stub 3 件＋b80/bc0/c40/c50 四件 own-body ④R262 沿留①②⑤⑥⑦⑧承原样。

## 验证结果

- 探针 evidence/parsers/probe_render_twinpair_ev.py **87/87 SELF-CHECK ALL PASS**＝--write 双跑＋--check 复跑同哈希 sha256 c25eb904ebb9b151fd3f1dfdc6ed6def93d1b42d40022f20f7ed096dd87aa6f4（摘要 evidence/summaries/render-twinpair-ev.txt 8073B 纯 LF；探针 sha256 5fd85b793fa48c79761299e0c9214f42b3077621da9c7ae64fa279c69d32f469 37978B）。
- PIN=builder .local/render-twinpair-ev-r263/（recon.py→facts.json→gen_probe.py）自 Game.dll 机械读数注入零手抄＝生成期检查侧红五笔全修检查侧（探针缺 __main__ 入口/sibling_a10 缺 insns·pre_bytes·ccwall·next3 字段/seq_map 三元组索引两处/站窗 after 偏移串两处/体带计数 17）＝机器读数零改动。
- cargo 面：纯取证零码零触及＝仅 evidence_index_format（EVIDENCE.md 触及）提交后加跑。
- 全量未跑〔多窗口令〕。

## 共享档账目（已构造·BLOBFILE 提交）

- **班中基点前移终态＝三笔** {7edbb14cf（MENU-FRONTGATE3-EV 续棒二·menu R535 尾差笔）→3e8089f1b（MENU-FRONTGATE3-EV 续棒三·menu R536）→79d75b038（AUDIO-NOTIFCHAIN3-EV·audio 轮 108·注记四十六落库·e0291/E-0291 行与本面同档异节＝本窗尾追加零触碰其行）}＝全异域异行零交集。
- docs/evidence/e0291.md（取证注记四十七·BLOBFILE 自 HEAD blob 79d75b038 纯 LF 尾追加·显式 --base·四十六节在基两节并存零触碰其行）＝blob sha256 7f7c8336…a580。
- docs/EVIDENCE.md（E-0291 行增补列＝早段瘦身迁详情档一笔〔「；pooldeep/poolget（轮 99/102）」删除＝承载＝注记三十三（AUDIO-POOLDEEP-EV 轮 99）/三十七（AUDIO-POOLGET-EV 轮 102）节头在档机械核〕＋尾 token「；TWINPAIR（R263）」＝格 159→147≤160·段全≤50·CR 守恒·恰一行差）＝blob sha256 35856e6f…a347。
- docs/tracks/tr-render.md（前沿 R263 置顶·动态锚第一条前沿行〔R262 行〕1:1 前插·未触区字节恒等断言内置）＝blob sha256 cc4c19ae…9efe。
- .zcode/plans/worldrender-parity-ledger.md（R263 节·同款）＝blob sha256 760a2627…2cc4。
- evidence/parsers/probe_render_twinpair_ev.py＋evidence/summaries/render-twinpair-ev.txt 两新件（PATH=blobfile 等号形）。
- 任务记录 .zcode/plans/render-twinpair-ev-20261220.md（工作树形·本件）。
- crates/ 零触碰＝工作件留 .local/render-twinpair-ev-r263/ 不入仓。
