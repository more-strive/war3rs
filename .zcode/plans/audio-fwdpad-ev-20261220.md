# 任务记录：AUDIO-FWDPAD-EV（audio 台账轮 109·取证窗·2026-12-20）

## 目标

轮 108 沿留移交①兑现＝0x6f107f80 转发垫五站宿主归容（0x6f10ab5c 站·域窗按需）。取证窗身份：只铺指定子系统面、零行为代码、零新 REA job、零 War3.exe 启动/attach/运行期探针、零视觉判读。

## 证据 ID 与依赖

- E-0291（docs/evidence/e0291.md）：轮 108 注记四十六（转发垫 own-body 全 SEQ＋族形 census＋五站清单）＋本窗新增注记四十九（让号：四十八被同批 RENDER-HOST920-EV render R264 先占·82481918e 落库保号）。
- E-0250 增补十八③（FUN_6f107f80＝mgr+0x254 回调分发体 28B/3 块 RET 0xc 既档）、增补十六（prov 排队体插入原语 FUN_6f10aa60 既档）。
- E-0278 C-B34（FUN_6f0f3470 22 条站表既档）/G5（slot17 尾委托核＋0x6f0f3350 包装体既档）：299（双掩码对空哨兵）。
- E-0231:1288（slot17=0x6f0f3350）、E-0269:65（[0x6fbc5fb0]＝JASS 会话管理器对象指针）、E-0211:972（[0x6fbc5fb0]+0x254＝0x6f0307e0）。
- PIN 链：probe_audio_notifchain3_ev ←轮 99..108 全链（CENSUS 1074/body_facts/callers_of 复用零重证）。
- Game.dll sha256 e04d1716…0c3a 动前实跑一致；零桥 capstone＋PE 直读（base 0x6f000000）。

## 实现范围（落档不落码）

1. 五站宿主归容总表：{0x6f0f34ac∈0x6f0f3470 / 0x6f0f34fc∈0x6f0f34c0 / 0x6f0f354c∈0x6f0f3510 / 0x6f0f359c∈0x6f0f3560}（轮 108 事实⑤ join 复钉）＋第五站 0x6f10ab5c∈**0x6f10ab20（本窗新钉·host_of/host_contain 双通道同解·idx18）**＝0x6f0f34 系四联族扩跨打包区五联。
2. 第五宿主 own-body extent PIN：[0x6f10ab20,0x6f10ab67) 71B/22 ret_cc9 pre_cc12 sha b007ddf7…；边界墙 cc12/cc9；体带 {0x6f10aa60 127B/45（e0250 既档 join）/0x6f10aae0 4B/2/0x6f10aaf0 36B/16/0x6f10ab70 25B/10}。
3. 第五宿主全 22 条 SEQ 逐句＋机械解＝同族模板第五件·常量变体 push 0·装配反转 (0,&对,实参)＝四件 (实参,&对,const) 互逆；派发实参形差 (ecx=尾调实参, edx=&对, stack=0) 如实登记不猜语义。
4. 装配形对拍：五体 push 序机读＋地址归一 masked sha 五枚互异（轮 108「常量装配形差异如实」扩为五体全钉·原文不回改）。
5. caller 谱：0x6f0f3470←0x6f0f337a∈0x6f0f3350（slot17 包装体既档 join）；0x6f0f3510←0x6f0f32d3∈孪生 0x6f0f3220（轮 107/108 join）；0x6f0f3560←0x6f0f23bf∈0x6f0f23b0 99B/30（新登记）；0x6f0f34c0 与 0x6f10ab20 E8/E9/dw 三通道全零＝静态零引用（双通道成立·注册域窗沿留）。
6. tr-audio 可写刀⑥登记＝JASS 通知链转发垫族转录面（垫＋五体＋上游链复读·终端 [[0x6fbc5fb0]+0x254] 函数指针转发·下游行为 UNPROVEN Pending；验收入口＝e0291-fwdpad-ev 摘要＋probe 60/60）。

## 未决项（沿留移交·轮 110 起）

- ①0x6f0f23b0 宿主域窗逐句（99B/30 ret_cc13·0x6f0f3560 caller·新登记·按需）。
- ②轮 108 清单②③④承原样：族四体常量差异逐句（族域窗另刀）/0x6f0307e0 own-body（Ipse 归属窗承原样）/实例 {+0x14,+0x18} 域写方（注册域窗）。
- ③0x6f10ab20 与 0x6f0f34c0 静态零引用通道＝注册域窗沿留（运行期注册通道未证·不猜语义）。
- ④轮 107 沿留②③④＋各轮承原样＋运行期件他机承原样。

## 验证结果（实际输出）

- 探针 evidence/parsers/probe_audio_fwdpad_ev.py：**60/60 SELF-CHECK ALL PASS**；--write 双跑＋--check 复跑同哈希 sha256 27705ee8ca483fc991edb9eef095286dd898e784d187a38508f5f2a0e2b062b6（摘要 evidence/summaries/e0291-fwdpad-ev.txt 4966B 纯 LF；探针 sha256 2b70e26121fcdb038d1200f77010d79d11cc5ba0eea047a28eda3dd6593d6705 19334B）。
- 生成期检查侧红两笔全 builder 侧（SEQ 行格式化 int 重转写/caller e8 列表取靶错位），机器读数零改动。
- evidence_index_format：blob 回灌工作树后 `cargo test --workspace --test evidence_index_format`＝6 passed 0 failed exit 0（跑前跑后 EVIDENCE.md sha256 对拍 IDENTICAL）。
- **全量未跑〔多窗口令〕**——本刀纯取证零码，无 cargo 行为面。

## 对账与基点

- 开工 fetch HEAD==origin/main==4f04618f2（调度基点）。
- 班中基点前移四笔：c3ede83c2（battle R608）→47d78ea22（menu R537 销案笔）→82481918e（render R264·e0291 注记四十八＋E-0291 行瘦身＝同档异节零触碰其行＋注记号让号改取四十九）→b5a5decbe（render 收班补笔）＝与本面零行为交集；共享档 blob 自落位前一刻 HEAD blob（b5a5decbe）现读重建·显式 --base。
- 占号四处核：台账「## 轮 109」零占用；注记四十九零占用；件名谱 fwdpad 零占用；tr-audio 前沿行现读轮 108 顺延。
- 盘面他窗在途件（M probe_render_sdbhost20_ev.py / M audio-hitcc-ev.txt / M render-sdbhost20-ev.txt / ?? .local_q2sub_ledger_tail.txt）零触碰零卷入。

## 账目

docs/evidence/e0291.md（注记四十九·BLOBFILE 尾追加）＋.zcode/plans/audio-asset-ledger.md（轮 109 节）＋docs/tracks/tr-audio.md（前沿行 1:1 锚替换＋可写刀⑥）＋docs/EVIDENCE.md（E-0291 行增补列合并瘦身＋尾 token FDPAD（R109）·格 153→151）＋两新件（probe/summary·PATH=blobfile）＋本任务记录（工作树形）。工作件留 .local/audio-fwdpad-ev-r109/ 不入仓。
