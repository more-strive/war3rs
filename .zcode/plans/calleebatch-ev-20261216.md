# 任务记录：CALLEEBATCH-EV（battle 台账 R401·纯取证零码）

- **日期/窗型**：2026-12-16；battle 线纯取证窗（轮询调度派出·GLM-5.3-Flash）；基点 HEAD=5f1a331f（fetch 后 origin/main 同点＝调度基点同点）。
- **目标**：消费 CTARGET-TAIL-EV2 R400 沿留移交①③④——①新 callee 业务名批量（Position/CControl 域·效果域·注册表访问器对·模型域·重验族·realize 族·set/get 原语族）③0x1160 事件 id 常量语义④[0x6fbed398] 业务名。

## 证据 ID 与资源/REA 依赖（查库先行命中即引）

e0178:55-60（CAgent 槽表 slot8/9/10/14/15 基体）、e0211:183/1181＋增补Z-3§3（'orp^' 观测域/FUN_6f0385c0 恒零定谳）、e0210:51（read word/dword·写 dword 原语）、e0219:45/86（FUN_6f04e050=写 u16 原语）、e0264:581（枚举注册形 FUN_6f18e490([0x6fbed148]) attack=6）、e0265:25（音频链经过点）、e0250:1666/189/1690（快照清/快照体/"Sync remove dead"）、e0231（双 dword 读）、e0247:114/e0248:84（空桩 join）、E-0250（Position vt）、e0335（容量保障语境）、E-0211（FUN_6f043dd0 上报体）、R398/R399/R400（借出链/九槽体级/常量槽读法）。零 REA job（桥冷＝零桥 capstone＋PE 直读通道）；基准哈希双符（War3.exe 487622df…5e0f2／Game.dll e04d1716…0c3a·探针内置断言）。

## 前身窗与留盘件消化

前身窗 TIMER-CLAMP-W（sess_48e8dbb3）＝R397 落码窗，其沿留①③④ 续棒面两次续跑未落库＝留盘未跟踪件 ctarget-tail-ev3 三件（任务记录/探针/摘要）。本窗按死窗留盘件配方消化：ListSessions+ReadSession 核现态（needs_attention·updatedAt 停滞>1h＝死窗判定成立）→其探针 `--check` 复跑 **61/0 同哈希 1703978c45ff9a49df9df7855c0a5e9133fea679c29c9b226b976df323271e13**（真字节复核通过）→钉值与结论复用，归档入本窗探针重跑自证；**残件三件零触碰不提交**（归属随其窗历史）。

## 定谳摘要（详 e0213.md 增补 CALLEEBATCH-EV R401）

1. **勘误裁定两条**：①留盘件「e0211:1181 勘误候选」销案——FUN_6f0385c0 恒零在库已定谳（e0211 增补Z-3§3 L1288＋勘正列表 L1319），1181 系 Z-2 历史段文本，本窗字节复核降为 join。②留盘件 S3 引用 E-ID e0210→e0264 勘正（枚举注册形锚在 e0264:581）。
2. **①七域 callee 业务名批量**：FUN_6f03c180＝'orp^'+'sop`' 观测记录装配上报体（SEH·记录 {+0 'orp^',+4 'sop`',+8=2,+0xc=[0x6fb59478]}→FUN_6f043dd0）；FUN_6f6a7760/6f6a7700＝[0x6fbed144]/[0x6fbed148] 双注册表惰建访问器对（工厂 FUN_6f18e390·populate FUN_6f6a74c0/6f6a6f50·R400「弹道带」称谓未证维持）；FUN_6f185a10＝模型 vt slot15 位置三元组 out 读原语（12B→edx）；FUN_6f6bcb00＝CGhostImage 位置/效果状态机步进体（bit10 持有挂接旗门复钉·效果应用 FUN_6f6a2090/6f3265c0 沿留）；FUN_6f275ee0/6f275ed0＝+0x1c4/+0x1e8 快照清 thunk 对同靶 FUN_6f275d90；FUN_6f1c8d30＝TRef 数组段批量释放体；FUN_6f76f010＝两跳包装（FUN_6f771060→FUN_6f7367c0）；set/get 原语族十体（e0210/e0219/e0231 join 字节复核）；Position/CControl 域与效果域六体＝在档名 join＋字节复核。
3. **③0x1160**＝'orp^' 观测域记录 dword2（id 槽）取值：CTriggerWar3 slot8 上报 16B 静态模板双枚（0x6f975400/0x6f9753f0·{0x5e70726f,0x60666c67,0x1160,2/1}）字节复核；CGhostImage slot8 体 FUN_6f6bcd20 以 0x1160 作 FUN_6f03c180 arg2 非零门参（不入记录）。'orp^' 域业务语义沿留（e0211:183 同）。
4. **④[0x6fbed398]**＝InstanceGenerator<CGhostImage> 静态单例槽（.data BSS 零填充区：段内偏移 0x94398 ≥ rsz 0x5f000；唯一写站 0x6f0176f6 `mov [0x6fbed398],0x6fa50c68` 生成器 vt 直写；FUN_6f6bd0b0=5B 地址 getter；COL 0x6facaa90→TD 0x6fbb2784 `.?AV?$InstanceGenerator@VCGhostImage@@@@` RTTI 自证）＝**勘误候选（登记不翻原文）**：R400「静态=0x343833db 非指针形数据」系 .data 越界读落 .reloc raw 区假值（SHOREBAND-EV 同款坑·成因复现钉内置）——真值面＝BSS 槽运行期 0→生成器 vt 构造。
5. **本窗增强 S10**＝全部 rel32 call/jmp 靶脚本化解析钉（7 call＋2 thunk·口算禁令）。

## 未决项（沿留移交 R402 起）

①FUN_6f6bcb00 三分支全转录＋效果应用体名（FUN_6f6a2090/6f3265c0）；②FUN_6f76f010 深层 callee 体级（FUN_6f771060/6f7367c0）＋双注册表键空间/populate 体语义；③'orp^' 域业务语义＋[0x6fb59478] 值域；④FUN_6f271290/6f275d90 体级；⑤[0x6fbed398] 生成器 create 体 0x6f6bcf30 与 'hgw+' 创建链；⑥R398 沿留⑦照录原样接转（R394 沿留③键码运行期·能力链余项·R393 ③④⑤⑥⑦）。

## 实现范围

纯取证零码：crates/ 零触碰；EVIDENCE.md/TRACKS.md 索引 token 零触碰（归收班窗）；他窗在途件（盘面 M 与未跟踪件）零触碰零代修零卷入；死窗留盘件 ctarget-tail-ev3 三件零触碰。

## 验证结果（实际输出）

- `python -I evidence/parsers/probe_calleebatch_ev.py --write`：**PASS=71 FAIL=0**（61 继承承留盘件＋10 本窗增强断言）；二次 `--write` 同哈希；`--check` 同哈希 `6d2036d19ace7e250884dfc592467bfd1ce26e1e6df3ec1df9512b59d4c069df`。
- 前窗留盘探针 `--check`：PASS=61 FAIL=0，同哈希 1703978c…（消化自证）。
- 独立核验脚本（.local/calleebatch-ev/verify_indep.py 不入仓）：分区表直读/naive 假值 0x343833db 复现（落 .reloc raw 区）/rel32 全靶/RTTI 名四路独立一致。
- 纯取证零 crates＝cargo 门不适用；全量未跑〔多窗口令〕。

## 账目

docs/evidence/e0213.md（增补 CALLEEBATCH-EV R401·BLOBFILE 自 5f1a331f HEAD blob 纯 LF 尾追加·显式 --base）＋.zcode/plans/battle-parity-ledger.md（R401 节·BLOBFILE 同口径）＋docs/tracks/tr-battle.md（前沿行 R401 插入·BLOBFILE 同口径）＋evidence/parsers/probe_calleebatch_ev.py＋evidence/summaries/calleebatch-ev-20261216.txt（两新件）＋本记录（新件 LF）。工作件留 .local/calleebatch-ev/ 不入仓。
