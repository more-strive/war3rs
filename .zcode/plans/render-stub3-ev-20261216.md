# RENDER-STUB3-EV 任务记录（render 台账 w44 第 111 轮·2026-12-16）

## 目标
消费任务书面「世界渲染线 w44 第110轮前沿沿留『续轮闭合桩三 caller 容器』＝三桩的 caller 容器体级闭合（隐桩 0x6f570168∈FUN_6f56feb0／隐桩 0x6f57deb2∈FUN_6f57dac0／显桩 0x6f5823d5∈FUN_6f582330·逐桩定谳宿主容器函数业务名、调用语境与桩的装载语义）」。纯取证零码·零 REA job（桥冷走零桥 capstone 通道）。

## 开工对账（任务书 vs 台账/证据档现读）
- fetch 后 HEAD `9b08e994`＝调度基点同点；班中他窗一笔先落 `2b43e793`（CLICKCONFIRM-EV battle R399·六 callee 面 0x6f043ff0/0x6f055c90/6f33b410/6f33b330＝与本窗零地址交集）。
- 前棒窗 CARGO-TIMER-EV（sess_8e1b5491）＝ListSessions 空（已收班 d3105c5f 后卸出·提交在 origin/main 祖先链）＝零复活撞车；其 .local/cargo-timer-ev/ 留盘件零触碰。
- **任务面消费裁定＝已被消费**：任务书面「桩三 caller 容器体级闭合」与台账 R110 节沿留（第 111 轮起＝FUN_6f6c5a20 宿主巨体等 Agile 域件）不符——该面实出自前沿行 R103 段，且已被消费：容器定位＝e0264 增补八 续轮追记④（R103 同窗续轮，int3/前函数尾真入口验证）已闭；容器业务名＝增补九 A/B（FUN_6f56feb0=订单带体·CAbility 载货实例域）＋增补十（FUN_6f57dac0=死亡解绑）＋R103（FUN_6f582330=载货环扫描体）已闭；桩装载语义＝增补八 C（隐桩 push 0/显桩 push 1→FUN_6f67c6a0 arg 分派）已闭；隐桩 caller① 站语境＝增补九 B 尾段已闭。按「范围已被并行窗消费」先例转对账核转，只做新节沿留未覆盖的余项。
- 余项清账面＝①隐桩 caller②（0x6f57deb2∈FUN_6f57dac0）站语境体级（在库只有分派入口句与 sub 站，无 0x6f57deb2 触发门）②显桩 caller（0x6f5823d5∈FUN_6f582330）站语境体级（在库只有「10 槽×0xc 计数→显支」一句）③两桩体（FUN_6f5873c0/FUN_6f588f70）全形字节级（在库只记调用形）④装载语义底层 FUN_6f67c6a0 全形复钉 ⑤顺带：增补十勘误候选①②（slot16/slot195）的字节裁定（本窗面直邻）。
- 台账取号：HEAD 台账末节现读＝第 110 轮＝顺延取 **R111**·零撞号；R110 沿留①③④（Agile 域）按其归属裁定（对局线计时域）本窗不取＝沿留移交原样接转。

## 证据 ID 与依赖
- 消费/引用（零重证）：e0264 增补八 C／增补八 续轮追记①–④／增补九 A·B·C／增补十 D／增补十一 A·B／增补十二（R397 已消费 timer_start_e0231 两级钳＝不重证）／E-0002（RTTI）。
- 新登记：e0264 **增补十三**（本窗·RENDER-STUB3-EV）；探针 `evidence/parsers/probe_render_stub3_ev.py`、摘要 `evidence/summaries/render-stub3-ev.txt`。
- 资源依赖：`testdata/WarcraftIIIFrozenThrone/Game.dll`（sha256 `e04d1716…0c3a` 班前实跑吻合）＋War3.exe（`487622df…5e0f2` 核对·零启动零 attach）。

## 实现范围（纯取证零码·crates/ 零触碰）
定谳面（详见 e0264 增补十三）：
1. 两桩体全形＝FUN_6f5873c0 隐桩解绑薄壳（26B/10 条）／FUN_6f588f70 显桩绑定薄壳（26B/10 条）——[this+0x30] host→FUN_6f038ae0 兜底→push 0/1+FUN_6f67c6a0→ret。
2. FUN_6f67c6a0 全形复钉（85B/28 条·双 ret 4）＝arg=0 有实例才解绑／arg≠0 等值门→惰建 COccupUI→绑定。
3. FUN_6f57dac0 体级＝五货运 slot195 共享卸载体（598B/327 条 ret 4）：分支A 全卸带（撤双计时器+清旗 ~0x300+'Achd' 查询〔FUN_6f53b570 新 4CC〕+FUN_6f570190 逐载卸放+sub [+0x74]）／分支B 单载卸放（宿主位卸放+十计数紧缩链 10 对）；公共尾段转移门（0x6f57dea4..0x6f57deb2）＝入带时非空∧卸后归零→隐桩。
4. FUN_6f582330 体级＝装载体（722B/255 条 ret 8）：早退面+主路径（十槽找空槽→vt+0x32c 空桩钩→活旗=~死亡位→'Bmil' 查询〔FUN_6f61bd50 新 4CC〕→TRef+'lga+' 槽柄对写入→add [+0x74]→单例走查→0x400 门）→显支转移门＝入带时空∧装载后非零→显桩。
5. 两转移门对偶定谳＝占用 UI 恰在载货计数非零区间绑定；隐桩 caller① 门字节复钉与增补九 B 对合。
6. 勘误裁定＝增补十 勘误候选①②字节复核成立（FUN_6f5899f0=slot16／FUN_6f57dac0=slot195·五表对合+slot194 基体返 0/Devour·Meat 覆写返 1）；新勘误候选登记一条（R106「九计数紧缩」与其自身区间 10 dword 张力·归其窗）。

## 未决项（沿留移交·第 112 轮起）
①FUN_6f570190（分支A 每载卸放体）全形与业务名 ②合作体业务名批（call 形态已在档·归能力域窗）③'Achd'/'Bmil' 键业务名（能力数据域·e0169 伴随键族沿留在先）④arg1 记录 +0xc 承载来源（运行期他机）⑤CargoDrop slot195 0x6f5637a0/slot15/slot16 业务面（'Adro' 域窗）⑥R110 沿留①③④ 与 R109 沿留③⑤ 原样接转。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_render_stub3_ev.py`＝**PASS 156 FAIL 0**（首跑 156/8 红全为探针自身钉值缺陷〔cmp 编码形 3bd8/rel32 高位笔误 ×2/lea 误作 add/xor 编码 33/prologue 钉长〕，逐笔对照真字节修正＝「自检红先核自己钉值」先例续证）。
- `--write` 后 `--check`＝**CHECK SAME-HASH**；摘要 `evidence/summaries/render-stub3-ev.txt` sha256 `ed3abb1ad14bb52b85fbb511b25feb938e03f56277d7010cb4c9d9ae10ea7cbc`（50 行·LF）。
- 零 cargo 面（纯取证零码·crates/ 零触碰）；全量未跑（多窗口令）。
- 基准哈希班前实跑：Game.dll `e04d1716603c…0c3a`／War3.exe `487622dfee2d…5e0f2` 双符。

## 收尾与账目
- 提交面：docs/evidence/e0264.md（增补十三·BLOBFILE 自 HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/worldrender-parity-ledger.md（R111 节·BLOBFILE 同口径）＋docs/tracks/tr-render.md（前沿行 R111 置顶·R110 降前序·BLOBFILE 同口径）＋本记录（新件 LF）＋探针/摘要两件入 evidence/。BLOBFILE 提交不回写工作树＝e0264.md/台账盘面维持陈旧 M 形属正常（先例在档）。
- EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入；反汇编工作件 .local/render-stub3-ev/ 留盘不入仓。
