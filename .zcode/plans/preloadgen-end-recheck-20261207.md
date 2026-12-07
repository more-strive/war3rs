# 任务记录：E-0221/E-0328 PreloadGenEnd 计时勘误取证窗（2026-12-07）

多窗口并行期本窗独立作业；全量未跑（多窗口令 2026-12-05）。

## 目标

独立复核并统一 PreloadGenEnd 第三行数值的权威契约：写码提交 ddbd516b 按原始字节链
计算经过秒数，而 e0221.md 增补节、e0328.md 增补三与摘要 S14 保留冲突公式
「N=u32(d×10^7)/1000.0」（勘误候选①移交面）。本窗逐站复算字节链、独立模型对拍、
S5 全文件字节逐项复核，裁决并落登记。纯取证窗：零 War3.exe 启动、零 attach、
零运行期探针、零新 REA job（原始结果全部复用）。

## 基准身份核对（开工实测）

| 文件 | SHA-256（实测=在档一致） |
|---|---|
| War3.exe | 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2 |
| Game.dll | e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a |
| Storm.dll | f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb |

## 证据 ID 与原始依赖（查库先行，全部复用，零新取证）

- E-0221 增补（12-07 未决3 闭合）＋消费注记（ddbd516b 勘误候选①）；摘要
  `e0221-preloadgen-end.txt` v1（fb0ed3ea…）；探针 v1（dd1f5650…）。
- E-0328 增补三（尾行钉值含旧式）＋消费注记三（候选随刀登记）。
- 既有 raw `out-20261207023045-e0221d-preloadgen-writer2-atui.json`
  （603ed7ee…六体 6/6）——FUN_6f216050/writer Ghidra 伪码第二通道复用。
- 产品面 `flow_save::preload_end_value`＋套件 `battle_preloadgen_end_e0221`
  八向量（对照面，只读不改）。

## 裁决范围与结论

**勘误②定谳：消费窗候选成立。** 旧式「u32((GetTickCount()−[mgr+0xC])×10^7)/1000.0」
为漏除 `_aulldiv ÷10^7` 的误建模（与增补节自身差链描述内部矛盾），增补节公式与
五向量（1000000.0/705032.7/2115098.1/2755359.7）作废。三方互证：

1. 字节链（capstone 复算）：conv 0x6f1550b0 偏置站（add 0xB6109100＋adc eax,2）后
   **体内 ×10^7 装填站 0x6f1550c8＋调用站 0x6f1550d4 call _allmul**（v1 未钉的缺口）
   ＋出参站；FUN_6f216050 sub/sbb 64 位差→push 0/0x989680→call _aulldiv→商 edx:eax；
   writer 0x6f212644 存 EAX（商低 dword）→SSE 全链 cvtdq2pd→shr 31→addsd
   {0.0,2^32}@0x6f9517c0→cvtpd2ps→divss 1000.0f→cvtps2pd→movsd→Storm!548 "%.01f"。
2. Ghidra 伪码（raw 复用）：`__aulldiv(差lo, 差hi−借位, 10000000, 0)`＋
   `(double)((float)((double)iVar4 + (&DAT_6f9517c0)[-(iVar4>>0x1f)]) / 1000.0)`。
3. 机械代数：conv 恒 <2^64（余量 115.7×）⇒ 差=(now−start)×10^7 mod 2^64；
   正常支恒整除还原 d（EAX=经过毫秒）；反向支 D64≡9551616 (mod 10^7)、
   EAX=(2133437386−δ) mod 2^32。

**权威契约＝%.1f( f32( f64(EAX) ÷ 1000.0f ) )＝经过秒数**（正常支）；13 向量
（f64 位型＋盘上串＋tie 分类）见 e0221.md 勘误②节与摘要 S14；S5 全文件样例尾值
换 `0.5`，其余字节（LF/CRLF 组成、0x5c 加倍、FIFO、收尾行）复核不变。

## 实现范围（取证窗：证据、探针、文档；零产品码）

1. `evidence/parsers/probe_e0221_preloadgen_end.py` v2：S14 数值模型换定谳版
   （Fraction 精确 f32 舍入单次舍入对齐 SSE）；补钉 14 站（conv ×10^7 装填/调用/
   出参/null 门、差链 sub/sbb、EAX 存储、SSE①②④⑥、writer 重载/取时复合站）；
   13 向量表（位型＋串＋tie）；新增 S18（适用范围界＋旧模型证伪输入＋tie 清单）；
   S5 样例更正。146/146 全绿，双跑同哈希。
2. 摘要 `e0221-preloadgen-end.txt` 重生成（7443eb0a…）。
3. `docs/evidence/e0221.md`：增补节公式行/空表行/向量行/未决4 加勘误②内联指针
   （历史文本不改）；文末新增「勘误②」节（认领/裁决依据/权威契约向量表/产物与
   产品对照/未决沿留）。
4. `docs/evidence/e0328.md`：增补三尾行公式行加作废指针；消费注记三候选段加
   定谳回执。
5. `docs/EVIDENCE.md` E-0221/E-0328 行、`docs/TRACKS.md` TR-STORM 行各一 token。
6. 诊断件 `.local/preloadgen-recheck/`（反汇编脚本＋独立模型脚本，可再生，不提交）。

## 产品对照（发现差异？）

**零差异**：`flow_save::preload_end_value` 与 `battle_preloadgen_end_e0221::
timing_value_bits_and_format` 八向量被本窗独立模型逐位复现（位型全同；非 tie 串
全同；(100,200) tie 行产品取偶侧=本模型偶侧候选，MSVCR120 方向未决两窗一致）。
无需后续写码窗改行为码；`flow_save.rs` 头注「勘误候选归取证窗复核」字样留给后续
写码窗顺手改「勘误②已定谳」（纯注释，非行为）。

## 未决项（沿留）

1. **%.01f 真 tie 舍入方向**（2133437.25：MSVCR120 vsprintf half-even vs
   half-away 未对拍）——真机对拍归他机/harness；输入已备（now=100/start=200）；
   方向无关 tie（3428404.75 两向同串）不受影响。
2. PreloadEnd 数值 JASS 语义读法（原未决4）：勘误②后更尖锐——原版把毫秒差直接当
   秒写盘，是否意图值=运行期对拍。
3. 其余 E-0221 未决原样（587 写通道全局、无界拷贝、clear 悬挂、真机落盘对拍）。

## 验证结果（实际输出）

| 项 | 结果 |
|---|---|
| 探针 v2 第一跑 | SUMMARY: passed=146 failed=0 total=146 |
| 探针 v2 第二跑 | 同上；摘要 sha256 两跑同=7443eb0a43602620c5b3963655c94c357e0d6f5fb8cbaa7d89b43bc06c11bad3 |
| 独立模型 numpy 交叉标定 | ALL MATCH（Fraction 精确 f32 舍入 vs np.float32 单次舍入逐向量位型同） |
| 产品八向量逐位对照 | 位型/串全同（脚本对拍，见探针与模型输出） |
| evidence_index_format | 5 passed / 0 failed（工作树态） |
| battle_preloadgen_end_e0221（同域回归，只读确认） | 10 passed / 0 failed |
| cargo check -p war3 --lib | Finished EXIT=0（本窗零 Rust 改动，确认基线绿） |
| 全量 | 未跑（多窗口令 2026-12-05） |

中途修正（如实记录）：探针 v2 首轮 5 条 FAIL 全系本窗读字节数与期望串长度差一
（read n 与断言串长不符），逐条改齐后 146/146；另 `Fraction` 导入缺漏一轮补上。
