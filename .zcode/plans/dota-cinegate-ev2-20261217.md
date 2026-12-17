# DOTA-CINEGATE-EV2 任务记录（2026-12-17·battle 台账 R472·续棒取证窗＝R471 沿留①②③闭合）

## 目标

续棒令：R471 沿留按需件自判挑 1–2 件成小刀。自判＝**①③组合＋②普查顺带**（④销案）；零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞/销案判定）

- ④FUN_6f3924a0＝**引用即闭销案**（e0333e 摘要「整函数钉 17 条 sha16=421d38a4f29df920」＋e0333 L489-490 既档面）。
- ①FUN_6f0aa130＝身份既档（e0126 勘误「CTextFrame::SetText」＋e0179「分工细读未档」＋e0192 用法）＝own-body extent 未档＝小空洞。
- ③FUN_6f39fca0＝e0209 既档 evt 映射（L92 evt0→蹦床/evt1→6f39f8b0/else 1）＝own-body extent 未档＝小空洞。

## 取证范围（零桥探针四段）

1. **E1 FUN_6f39fca0 own-body** [0x6f39fca0,0x6f39fccc) 44B/17 条 ret 4＝CinematicPanel slot3 分派器（evt+8 事件码→evt0 蹦床/evt1→6f39f8b0/else 恒返 1）＋**caller 三通道全零＝vt-only**（e0192 纪律同形）＝沿留③闭合。
2. **E2 evt1 臂 FUN_6f39f8b0** 27B/7 条＝[+0x1b4]→FUN_6f3afbb0（新 callee 沿留）。
3. **E3 FUN_6f0aa130 own-body** [0x6f0aa130,0x6f0aa20e) 222B/62 条 ret 4＝SetText 判零两支（null→0x6f0aa19e 置空支/非零→6f1206e2 度量→[+0x1e8]/[+0x1e4] 容量域门→6f0a94b0＋写入环）＋**6f392740 两站 push 0=SetText(null) 置空**（R471 定谳①互证）＋caller E8 恰 232/E9 恰 4/imm32 零＝沿留①闭合。
4. **E4 FUN_6f7c0420 caller 全谱**＝E8 恰 62/E9 恰 10/imm32 零＝跨域共享清理原语（菜单带 30+ 站主体·既档站全在列：R471 own-body 两站/e0333e 清忙位两站/0x3a2ab0 包装族/R471 补间清理两站）＋own-body 复钉 52B/13 条＝沿留②闭合。

## 定谳

①slot3 分派器（vt-only）；②evt1 臂＝[+0x1b4]→6f3afbb0；③SetText extent 补钉（置空语义互证）；④6f7c0420＝全局 UI 子对象清理原语（非 cine 专用）——**R471 沿留①②③就此闭合**。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev2.py`：**43 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `1772b0cab21fc65534934c0fb082882cca22fca404af5453b2e291f9fe9e8f2c`（摘要 780B 纯 LF）；`--check` PASS 43 FAIL 0。
- 自检红五轮全自身面：E1/E3 索引错位（侦察序列逐条对）；check 三参签名误用；E5 索引两轮。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=origin/main＝台账末节现读 **R471**＝本窗取 **R472** 零撞号。
- crates/ 零触碰；e0333.md 零触碰（NORMBOX-W 域）；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补二节·盘面 w/lf 直追加）＋battle 台账 R472 节＋docs/tracks/tr-battle.md（前沿行 R472 置顶）＋evidence/parsers/probe_e0328_cinegate_ev2.py＋evidence/summaries/e0328-cinegate-ev2.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev2/ 不入仓。
