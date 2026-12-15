# 任务记录：EDGE-PUMP3-EV 注册核收口＋cookie 尾体续取证窗（battle 台账 R391·纯取证零码·零 REA job 桥冷零桥）

日期：2026-12-15　模型：GLM-5.3-Flash　分支：main

## 目标

WATCHER 续棒令：消费本窗 R390（0f3fee38）沿留移交①②——①FUN_6f056b10 注册核 336B 余段②FUN_6f355730 尾臂 FUN_6f771125 身份。

## 证据 ID 与查库先行

- E-0338 EV2 增补① S2 节（FUN_6f056b10 已逐体在档 336B/129 条＋字段角色 node{+0 环,+4=键=ECX,+0xc=EDX＝送达码,+8=target 引用计数++}·ret 0xc）＝①销案材料
- E-0169 附带收口候选（FUN_6f771125=CRT 栈 cookie 校验体·次槽67 尾调上下文定名·未体级证实）＋E-0127 未决1（尾调语义嫌疑「刷新/失效钩子」）＝②证实/销案材料
- E-0141（FUN_6f0566b0 插入收尾）＋e0020（CampaignMenu 尾组）＝语境 join

## 资源/REA 依赖

零 REA job（桥冷零桥）；零 War3.exe 启动/attach；零运行期探针；零视觉判读；零 unicorn/执行台。Game.dll sha256 探针 T0 复验一致。

## 实现范围（纯取证零码）

- 探针 evidence/parsers/probe_edge_pump3_ev_cookie_tail.py：T1 FUN_6f771125 体级四钉／T2 cookie 全局同址 join／T3 caller 尾调站复验（FUN_6f023240＋FUN_6f355730）／T4 注册核尾段四钉。
- 摘要 evidence/summaries/edge-pump3-ev-cookie-tail-20261215.txt（--write/--check 双跑同哈希 41c9187f…79a60）。
- e0213.md 增补（BLOBFILE 自 HEAD blob LF 尾追加）；台账 R391 节；tr-battle 前沿行 R391 插入。

## 定谳摘要

- ①销案＝e0338 S2 节逐体在档；R390 复验窗 cap 0x160 实已覆盖全体（体界 0x150＝无余段，沿留解除）；本窗四钉对拍 join（送达码读站 0x6f056c25／inc [ebx+4] 引用计数++ 0x6f056c2f／mov [edi+8],ebx 写站 0x6f056c41／ret 0xc 0x6f056c5d）；收尾 call @0x6f056c54 机械解目标 0x6f0566af（E-0141 名 FUN_6f0566b0 相邻 1 字节·不裁决）；字段角色读法对合＝R390「键/载荷」在 e0338 口径精化为「送达码」，CControl 语境「载荷」两语境并存非勘误。
- ②定谳＝**FUN_6f771125 = CRT __security_check_cookie**（0xF 字节：cmp ecx,[0x6fb6a774]／jne+2／F3 C3 rep ret／失败支 jmp 0x6f771c63 __report_gsfailure 机械解）＝cookie 全局与 FUN_6f355730 序言 @0x6f355736 同址自证＝E-0169 收口候选证实＋E-0127 未决1 销案（纯校验体无业务副作用·钩子嫌疑否证）；caller 尾配对三 join（FUN_6f023240 站 3 处／FUN_6f355730 站 0x6f355821／e0020·e0338④ 同域照录）；调用站读法注记＝MSVC /GS cookie 配对编译器产物·消费读法可忽略。

## 未决项（沿留移交 R392 起）

①FUN_6f355730 静态孤儿运行期可达性（运行期他机纪律维持）②产品接线维持 R349 口径（运行期源闭合后归写码窗）③R388 沿留①④⑤⑥原样照录维持。**R389→R390→R391 注册域静态面全清。**

## 验证结果

- 探针 --write：14 PASS / 0 FAIL（rc=0），摘要 sha256 41c9187f3440b01476ead53a37faa2824db040acfc76df34ad38d62c01079a60；--check same=True。
- 自检红两笔全自身缺陷修正（序言 imm 偏移 6 非 4；ret 窗长差 1 字节 0x3b 窗）。
- 纯取证零 crates＝cargo 门不适用；全量未跑（多窗口令）。
