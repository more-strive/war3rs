# 任务记录：HUD 0-quads 归因取证刀（TR-GLUE/TR-RENDER 交界）

日期：2026-11-14；窗口=纯取证窗（零行为代码零 REA 外新投）；基=共享树（多窗在途，本窗只动自己刀面）。

## 目标（任务书三目标）

① DialogBackdrop/ControlBackdrop 运行期布局写方（E-0177 GOM 域+E-0193 ctor 域交叉）——HUD 动态班轮1 注记「运行期布局写方未证」收口；
② slot55 居中锚 FDF 缺位面级解释（E-0166⑤ FUN_6f09fee0 建入端与 E-0222 SetPoint 写链对账）；
③ 顺带收口 E-0183①：war3skins 种族节（Human/Orc/Undead/NightElf）选择写方（game_hud 未决⑧ 的引擎侧真实选择者）。

## 证据 ID 与查库先行

- 消费既有：E-0209（消费注记四 归因主体/未决②③）、E-0177（G2 slot55）、E-0193（ctor 域/事实H）、E-0166（⑤ 建入端）、E-0222（bd750/bd8a0/六求值器/施加方）、E-0183（① 映射链）、E-0155/0156/0157（皮肤链）、E-0164（CDialog ctor）、E-0165（splash）、E-0140/E-0143（布局族）、E-0069/e0085（属性处理器带）、E-0052/E-0059/E-0064（工厂链/槽55）、E-0212（CCustomData 交叉）、E-0108（控件族）、E-0005（缺省分辨率）。
- 零桥复用既有 raw：e0177b（GOM slot55 asm）、e0220d（bd8a0 callers 全表）、e0220b（bd750 callers 87 站）。

## 产物（全登记）

- 14 job：evidence/jobs/job-hudbd-{a,c,d,e,f,g,h,i,j,k,l,m,n}-*.json + job-skin-a-sections.json。
- 14 raw：evidence/raw/out-2026111413*/2026111414*-{hudbd-*,skin-a-sections-*.json}（sha256 全值见摘要头清单）。
- 探针：evidence/parsers/probe_hudbd_corpus.py（双跑同哈希 ceb5c6c51dc45927…）。
- 摘要：evidence/summaries/hudbd-corpus.txt（646 行，语料面）+ evidence/summaries/hudbd-backdrop-skin.txt（自足主摘要：asm 逐行/偏移/施加表/可修口径）。
- 原档增补节（不占新号）：e0209（消费注记五=主交付）、e0177（0.05f 勘误+绑定对）、e0166（⑤ 对账）、e0183（① 收口）、e0156（② 勘误）、e0157（§⑧ 勘误候选）、e0164/e0165（ctor bd750 转录勘正）、e0222（bd750 调用形补全）。
- EVIDENCE.md：上述 9 行增补列追加。

## 定谳摘要

- ①背板机制（asm 级）：DIALOG 施加体 0x6f094510→绑定趟 FUN_6f08b4e0（def+0x44 子链按名+型门→子定义指针 def+0x128/12c/130+consumed）→背板子定义施加到 **CDialog ctor 内建 CBackdropFrame(+0x168)**（BACKDROP 施加体 0x6f0932b0 纹理域直写 +0x1b8..0x1d8）；几何=ctor `bd750(背板+0xb4, 对话框+0xb4, 1)` SetAllPoints（0x6f0abe4a–5d 指令级）。CONTROL=FUN_6f0be5a0 四态预建（CControl.cpp:0x343 带，各 bd750 填满+隐藏，+0x1bc/1c0/1c4/1c8）。**FDF 背板子帧不产生独立运行帧**（FUN_6f0957b0 实例化趟跳过 consumed）。STRSET 句柄偏移：Control 四态=帧+0x128/134/140/14c；Dialog 三=CDialog+0x104/110/11c。
- ②居中锚：bd8a0(ECX=this+0xb4, slot4, relative=CGameUI+0xb4(NULL 回落), id4, (0,0.05f))；**勘误 E-0177 0.108f→0.05f**；语料 20/20 DIALOG 零 SetPoint=全族「根位置=代码面」不变量；根矩形=Width/Height（FUN_6f096a70→bd960/bd7c0）+中锚经 E-0222 中列/中行求值器 derive 反射全解。
- ③皮肤选择者：FUN_6f1cc520（世界启动编排 caller，种族域 +0x260 跳转表 race1=Human/2=Orc/3=Undead/4=NightElf/5=Demon，default=Human）→`MOV ECX,<种族名>; JMP 0x6f3392c0`=**SetActiveSkin（DAT_6fbe5d88=活动皮肤名指针，E-0157 §⑧ 勘误候选）**；对局面 FUN_6f2e5ca0（1=Orc/2=Undead/3=NightElf/else Human）；SetScreen 恒 Human。[Main] 节 Skins 键值表 token 枚举（E-0156② 勘误）→各皮肤节键值装注册表+恒 Default；读侧 FUN_6f3255d0/CLoading slot55 EDX=种族名→FUN_6f324ad0。

## 未决（沿留）

①FUN_6f080680（CONTROL 绑定趟）体未投；②BACKDROP 施加体 +0x1b8..0x1d8 九域→属性名全映射；③FUN_6f1c3330(+0x260) 对象身份+FUN_6f1c58b0 上下文；④E-0157 勘误候选完整化（6f323b70/6f326230 体）；⑤BACKDROP 施加体纹理安装 FUN_6f0a6490 深层。均登记于 e0209 消费注记五/摘要。

## 验证结果

- Game.dll sha256 开工首动作复算 match（e04d1716…）；14 job 78 调用全 subject.digest 钉同值、零 isError。
- evidence_index_format **5/5 绿**（EVIDENCE 9 行增补列守纪律）。
- 语料探针双跑同哈希（ceb5c6c5…，初版路径回显非确定性已修=abspath 规范化）。
- 纯取证班零行为代码零 src/ 触碰；git numstat 自查：9 原档纯追加（4..32 行/0 删）+EVIDENCE 9/9 行替换，他窗在途件零交集。
- REA 纪律：共享桥 driver 复用（冷导入一次），零 --stop、零切目标、spool 队列与他窗共存。
