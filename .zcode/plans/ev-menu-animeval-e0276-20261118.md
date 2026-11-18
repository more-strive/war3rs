# 菜单模型动画求值/骨骼调色板/相机取证窗（E-0276，2026-11-18）

## 目标与范围

消除菜单预览动画与相机中的工程假设：序列选择→采样时间、lineType 插值公式、
节点局部矩阵、GNDX→MTGC/MATS→0x30 调色板构建链、菜单 CAMS/KCTR/KTTR/KCRL/KCVS
消费、菜单动画事件检测面。纯静态 REA+资源离线解析，零行为代码、零启动/attach。

## 基准与工作区

- War3.exe `487622df…e0f2` / Game.dll `e04d1716…d0c3a` 开工实测吻合。
- worktree `D:/code/GameCode/war3rs-w18`（detached 98f1d85e；testdata Junction 引主树）；
  target `D:/code/GameCode/war3rs-w18/target`（本窗未编译大件，仅测试运行时创建）。
- 基审计 `menu-restoration-readiness-20261118.md`（98f1d85e）。

## 证据与依赖

- **E-0276**（新登记）：20 有效 job + 2 零证据件（死驱动窗口如实留档）；
  详情 `docs/evidence/e0276.md`；摘要 `evidence/summaries/e0276-menu-animeval.txt`
  （自足）+ `e0276-menu-anim-anchors.txt`（真档锚）；
  探针 `evidence/parsers/probe_e0276_menu_anim_anchors.py`（双跑同哈希
  `177fb91a6ee438878757a7624b66c90216337a96ac504d9e6cf3735d3a4ec00b`）。
- 承接：E-0265 U-A/U-①/U-B（收口）、E-0260 ③（首员承载证伪）、E-0235 未决10
  （CAMS ctor）、E-0254 未决⑥（矩阵栈宿主）、E-0268 R2′（相机终站向量）。
- 依赖登记：E-0270（媒体时长/完成通知——本窗仅登记不开发导航）。

## 主要定谳（详见 e0276.md）

1. lineType 2=Hermite 基表 @0x6fb6a8b0、3=Bezier Bernstein 基表 @0x6fb6a8f0
   （字节直证，勘正社区口径对调）；公式 out=a.value·φ0+a.outTan·φ1+b.inTan·φ2+b.value·φ3；
   1=线性；0/default=首帧保持；>3 不写。
2. 序列时间域：全局序列 GLBS 取模回绕；序列支每序列当前时间=[[节点+8]+seq*0x10]；
   非循环=节点 flags(0x54) bit0 尾帧保持；帧推进前向扫描。
3. U-① 多骨组=成员 0x30 矩阵逐分量等权平均（1 拷贝/2 ×0.5/3 ×⅓/N 累加除 N）。
4. 调色板=全局 DAT_6fbc6bd0（FUN_6f138ff0/FUN_6f139060）+姿态阵 DAT_6fbc6b60 双数组；
   安装 asm 全钉（FUN_6f13a510）。
5. 菜单驱动：槽 12 thunk=CSpawn+收集对；槽 11→FUN_6f7637e0 逐 0x3c 实例
   （scale 1.0/1.5 门）→FUN_6f12f0a0 求值根（矩阵栈 DAT_6fbee648）；相机链
   FUN_6f18e700(3)/FUN_6f33d280 全局对；CAMS ctor FUN_6f837400。

## 未决（残项，见 e0276.md 尾七项）

T·R·S 三施加体（FUN_6f77e4f0/eb40/fe10：PIVT+四元数 slerp 裁决）、相机→基/投影
终站（FUN_6f1991a0/6f19f360）、KEVT +0xb8 游标、billboard 臂语义、可见度量化
asm 复核、求值 ctx 逐域、相机实例值流。

## 验证

- 探针双跑同哈希（177fb91a…）；全 raw subject.digest=Game.dll 基线逐份一致。
- `git diff --check` 通过；evidence_index_format 回归=提交前实跑（结果见最终回复）。
- 本窗零 Rust 改动，不跑全量 test/build（不冒充游戏测试）。

## 事故与协作记录

- 共享驱动两次被畸形 job（calls 对象形）打死：本窗两次改名隔离
  （`*.bad-quarantine-w18-calls-not-array`，内容保留），驱动自愈。
- 让号：开工首投 e0274a（09:55:33）→A 窗 e0274a-drawpass（09:58:24）四件在途、
  C 窗 e0275a；按后到让号改登 E-0276。
