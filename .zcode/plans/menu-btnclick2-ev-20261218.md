# MENU-BTNCLICK2-EV 任务记录（2026-12-18 第 2 次续棒·台账 R469（原取 R468 被 MENU-BTNCLICK-W 先落库保号让号））

## 目标
R467（MENU-BTNCOL-EV）沿留移交③闭合：COC 按钮 ConfirmOKButton/ConfirmCancelButton 点击→close(kind) 链（slot57/58 候选）＋0x6f0abf60/0x6f0abf70 回调体语义。

## 证据 ID 与依赖
- 消费既档（零重证）：E-0315（高层图景：slot57/58 拆钟回发＋case 0x17/0x18＋slot25 键注册＋FUN_6f29f580 布防 15s/1.0f repeat＋0x6f0ac090/0x6f0ac0d0 注册确认/取消）；E-0178 H4（0x6f0ac020＝0x40120064/65 二分支族分发器既档）；E-0178 §D（0x6f290210 三键 ConfirmOKButton/ConfirmCancelButton/OptionsTimeoutValue）；E-0102（类别键家族＋观察者哈希查询 0x6f0566d0＋fire 链 vt+0x10）；E-0272 事实①（OptionsMenu::slot55=0x6f2902c0）；E-0246 批 f（slot57/58=0x6f296150/0x6f296160·+0x178 域·0x6f299130 归零支 0x6f0abf70）。
- 新取证：`evidence/parsers/probe_e246g_cocbtn.py`（零桥 capstone 5.0.7＋PE 直读）→ `evidence/summaries/e246g-cocbtn.txt`（**65/65 PASS，双跑同哈希 `09dd29120e1a1c9e45f56860124ea5c5623da0ce689940696926a995a433806e`**，纯 LF 4962B）；基线 Game.dll `e04d1716…0c3a`。零 REA job、零 War3.exe、零视觉判读。

## 定谳（详见 docs/evidence/e0246.md 批 g 节）
1. **COC::slot55 装配体 0x6f290210 全形**（0xB0 体；体界 0x6f2902c0=OptionsMenu::slot55 起点——两 slot55 并存的体界勘正注记）：三绑定键串直读互证 ConfirmOKButton→+0x16c/ConfirmCancelButton→+0x170/OptionsTimeoutValue→+0x174；FUN_6f0ac110(OK 帧)/FUN_6f0ac160(Cancel 帧) 注册站；**零 FUN_6f0bf020 站（E8 扫描断言）＝非 CD3 事件号形**。
2. **「COC 按钮→close(kind) 链」否证定谳＝类别键观察者形**：FUN_6f0ac110=0x40120065（确认键）注册包装/FUN_6f0ac160=0x40120064（取消键）——E-0102 类别键家族新成员 0x4012006x 对；slot57/58=拆钟 thunk（`add ecx,0x178; jmp 0x6f7c0420`；基类默认 0x6f0ac000/0x6f0ac010 裸 ret 空体＝批 f DIFF 语义闭环）；COC 主表 59 槽零 FUN_6f28db50 复验。
3. **回调壳**：0x6f0abf60/70 两 thunk→0x6f0abf80/0x6f0abfc0＝虚调 vt+0xe4/0xe8（槽 57/58 拆钟）→类别键 0x40120065/0x40120064 观察者查询（0x6f0566d0）→写全局事件结构（键域 [0x6fb663a4]/对象域 [0x6fb663ac]）→vt+0x10 fire——**倒计时超时按取消处理**（批 f 0x6f299130 归零支 call 0x6f0abf70＝fire 取消键）。
4. **slot25=0x6f297d50 键注册编排**（0x28 体）：0x201/0x200→FUN_6f09c700 注册→尾跳 0x6f29f580（e0315 既档对合）；0x6f0ac020 基类槽3 0x40120064/65 双门复钉（E-0178 H4 对合）。

## 未决项（移交 R469 起，均按需域窗）
①OK/Cancel 钮帧作为观察者收到 fire 后的处理体（E-0102 fire 链机制下钮帧专有段）；②0x6f0ac090/0x6f0ac0d0 注册包装体级（OptionsMenu 侧 0x17/0x18 回发注册）；③[0x6fb6639c] 事件结构 vtable 0x6f95b834 类身份。

## 实现范围
纯取证零码：e0246.md 批 g 节＋EVIDENCE.md E-0246 行增补列（BLOBFILE 重基 af6fe828 保他窗 E-0333 行）＋tr-glue.md 前沿 R468 置顶＋台账 R468 节＋探针＋摘要＋本记录。零 crates 触碰。

## 验证结果（实际输出）
- `python -I evidence/parsers/probe_e246g_cocbtn.py` 两连跑全 PASS（65/65），摘要 sha256 双跑同值 `09dd2912…806e`（自检红六笔全自身断言写法缺陷——读宽 3 笔/rel32 直解码 3 笔，机器读数为准修正；S4 体界首版断言撞 0x6f0abfc0 实际体长 0x39 修正并顺带钉基类 slot57/58 裸 ret 空体）。
- `cargo test --test evidence_index_format` 隔离树（archive HEAD＋本窗件＋独立 target）：**5 passed / 1 failed**——唯一红＝E-0264 开发列 119 字超 100（HEAD 既有红归其域窗）；本窗 E-0246 行合规。
- 全量未跑（多窗口令）。
