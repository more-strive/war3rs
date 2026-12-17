# DOTA-CINEGATE-EV5 任务记录（2026-12-18·battle 台账 R476·续棒取证窗＝R475 沿留①②闭合）

## 目标

续棒令（深夜拆小批）：R475 沿留①FUN_6f185aa0 own-body＋②FUN_6f3afbb0 内业 callee 族两件组合。零桥 capstone＋PE 直读；零 REA job 零 War3.exe 启动/attach 零运行期探针 零视觉判读。

## 查库（空洞判定）

- 两目标 own-body 全库零在档（仅 e0328 自窗摘要调用面提及）＝空洞成立。
- ②面口径＝62 条全 call 站枚举（0x6f3a78d0 递归内调/外 caller 面＝R473/R474 既档不重开）。

## 取证范围（探针三段）

1. **E1 FUN_6f185aa0 own-body** [0x6f185aa0,0x6f185b4c) 172B/51 条 ret（双出口）＝cookie 0x6fb6a774＋[ecx+0x30] 槽门（零→xor eax/ret 8）→局部缓冲 [ebp-0x110]＋[ebp+0xc] and 4 位门＋ecx+=0x18＋尾 cookie 校验 0x6f771125＝栈缓冲/标志位处理体（语义面沿留）；caller＝E8 含 0x6f3a78fa（R474 既档站复钉）。
2. **E2 FUN_6f3afbb0 全 call 站枚举恰 7**＝站序 {FRAME_FETCH/getter/6f322e40/6f322e10/6f186590/6f184f00/cookie}＝内业 callee 族枚举闭合。
3. **E3 四 callee extent/形态**：6f322e40 22B/7 条（配置槽读取微体·键 0x6f98aaa4→[+0x100]·6f327020 静态键 tag 查原语）；6f322e10 70B/26 条（同族双值·键 0x6f98aaf4→[+0x100]/[+0x104]）；6f186590 652B/226 条 ret 8（大体 own-body 沿留）；6f184f00 29B/12 条 ret 8（vt+0xc 五参透传薄包装·float 参）。

## 定谳

①[+0x1a8] 槽 getter/校验面 own-body（caller 复钉）＝R475 沿留①闭合；②内业 callee 族枚举恰 7（新 callee 四）＝R475 沿留②闭合。

## 验证结果（实际输出）

- 探针 `evidence/parsers/probe_e0328_cinegate_ev5.py`：**31 PASS / 0 FAIL**。
- `--write` 双跑同哈希 sha256 `d646248f105714a97cc7a9198113aa5b6483e9c93f7711220424f35c4407560e`（摘要 754B 纯 LF）；`--check` PASS 31 FAIL 0。
- 自检红五轮全自身面：capstone `ret` 尾空格；contains 函数 str/tuple 双形；eq 缺 want；裸 op_str 无地址前缀断言。机器读数为准钉值零改动。
- 纯取证零 crates（cargo 门不适用）；全量不适用。

## 对账与取号

- fetch 后 HEAD=origin/main＝台账末节现读 **R475**＝本窗取 **R476** 零撞号。
- crates/ 零触碰；e0333.md 零触碰；他窗在途件零触碰；共享档增量走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。

## 账目

docs/evidence/e0328.md（增补五节·盘面 w/lf 直追加）＋battle 台账 R476 节＋docs/tracks/tr-battle.md（前沿行 R476 置顶）＋evidence/parsers/probe_e0328_cinegate_ev5.py＋evidence/summaries/e0328-cinegate-ev5.txt＋本记录新件＝EVIDENCE.md/TRACKS.md 索引 token 零触碰＝工作件留 .local/dota-cinegate-ev5/ 不入仓。
