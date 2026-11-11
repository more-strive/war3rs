# 无人排产施工拓扑（BACKLOG）

立档日期：2026-11-11。定位：`docs/matrix.md` 是**取证目录**（PROJECT.md），本档是
**施工顺序**——自动窗（无人排产会话）领面的唯一依据。本档只承载拓扑与准入/准出，
不承载事实（事实归 EVIDENCE 两级制）。

## 领面协议（自动窗每班执行）

1. **核树**：`git status` + `git log -3` 确认 HEAD；扫在途五件套——① EVIDENCE.md 工作尾认领段
   ② 详情档内认领块 ③ `docs/evidence/` 未跟踪 `eXXXX.md` ④ 未跟踪 `evidence/jobs|raw` ⑤
   **`crates/war3/src|tests` 未跟踪模块**（占面凭据常先于认领块出现）。
2. **选面**：自上而下取第一个「自由」面；在途面跳过；阻塞面绝不越级。
3. **认领**：把认领块写入该面条目对应的详情档（或 EVIDENCE.md 工作尾）——先认领保号。
4. **执行**：取证窗/写码窗纪律见根 AGENTS.md（取证窗铺满子系统面登记 E-ID 退场；写码窗
   消费已登记证据、零桥或按需走查库→投 job→登记循环）。
5. **收口**：验证（`./war3rs.ps1 test`/build 实际输出；取证刀=探针断言+双跑同哈希）→
   登记 → `python -I scripts/window_stage.py commit -F <msg> <paths>` 退场（绝不裸 `git commit`）。
6. **禁止**：修改本档拓扑、跨层领面、并行抢同一面、把「部分证据」未闭合面当消费依据写行为码。
   发现拓扑错误/证据矛盾：登记未决项即退场，拓扑由人工修。

## L0 人工关口（自动窗不可执行）

| 号 | 关口 | 触发时机 |
|---|---|---|
| K1 | 动态验证 harness ADR（docs/adr/0001）审定 | **已审定（2026-11-11 五审定点裁决在 ADR 文末）** |
| K2 | harness 实现验收（输入录制/状态导出/像素哈希管线） | K1 审后首版交付时 |
| K3 | 阶段验收：P0 主菜单链收口判定；P1 逐页验收；P2 matrix §3 立行批准 | 各层准出时 |
| K4 | 环境依赖：录像语料跨机（D:/Game/Warcraft III-1.26 在他机）；MPQ 压缩槽 0x01/0x40/0x80 零样本无真档验证途径的放弃口径 | 任一阻塞面被撞到时 |
| K5 | 本档拓扑修订 | 自动窗登记拓扑错误时 |

## L1 自由面（立即可领，按杠杆排序）

### 取证面（共享桥，零代码冲突，自动窗首选）

| 面 | 内容（证据锚） | 准出 | 解锁 |
|---|---|---|---|
| F-EVT-SRC | CControl 槽60/61 → 屏槽3 事件号起源链：E-0074 延伸 + 槽55 注册对（E-0064 面）逐屏事件号↔控件绑定 | 起源链契约闭合 + 每屏事件号表 | 全部屏行「逐事件号处理器语义」+ 屏幕运行时实现 |
| F-G1-TAIL | G1 设备链收尾：E-0021/22/56 未决（GL 初始状态重放逐值、gamma 存值器、上游链、消息泵宿主外框） | G1 门槛判定满足（RENDER.md） | S0 winit/wgpu 空循环 |
| F-CTRL | glue 控件族契约：CGlue{Button,CheckBox,EditBox,PopupMenu,TextButton,ToolTip}War3 + CSimpleGlueFrame + CScreenFrame 逐控件（matrix 待取证） | 控件 vtable/构造/行为契约逐个登记 | 控件运行时实现、首屏交互 |
| F-FDC0 | fdc0 token 名表基址 + 0x100..0x1ea 全表 dump（E-0085 未决④；E-0079 字典+1 位移成因） | 名表活档 dump + 位移成因定案 | 错误文面 token 名精确化、块域语句 token 定名（未决⑥） |
| F-ENUMTBL | 七张枚举查表内容 dump（E-0085 未决⑤；E-0097 已裁 ADD 名，余表） | 逐表 {名,值} 全量 | TextMode/Justification(t6)/HighlightAlphaMode/HighlightType/ListBoxItem 枚举语义产品化 |
| F-BLP-GL | BLP TGA 分支 + GL 纹理上传链（E-0046 部分证据收口） | 上传链逐状态登记 | S1 BLP→纹理切片 |
| F-AUDIO-ST | 音频查找/播放静态消费面（E-0029 表已产品化；消费链 FUN 逐体） | 静态消费链契约闭合 | 音频运行时行为（动态部分留 harness） |
| F-BNET-ST | Battle.net 静态面：CBattleNet* 其余对话框族 + CAdManager 广告面 + CNetGlueGameSetup/TeamGameSetup（matrix 待取证行） | 静态结构面登记 | 联网表面实现（服务端最后，PROJECT.md） |
| F-LOADSRC | 装载序剩余：med/low 质量档触发、teen 分支、版本门控失败面（E-0003/0006 未决） | 分支逐一定案或登记零样本留 harness | 启动链完整性 |

### 写码面（消费已闭合证据，需核该面源文件无他窗在途）

| 面 | 内容（消费锚） | 准入 | 准出 |
|---|---|---|---|
| F-FRAMEDEF-ATTR | 106 fnA→属性名值文法分类表产品化进 framedef.rs（E-0083/E-0085 在库；E-0097 已做文法层，此刀做每属性名→读法映射+校验） | fdf/value.rs(E-0097) 已落库 ✓ | 170 条属性逐名值读法表 + 语料 shape 断言 |
| F-FONT-IMPL | 字体装载链落码：SIMPLEFONTSTRINGREGHASH+SIMPLEFONT 注册表、war3skins 消费、FRIZQT 回退链（E-0077/E-0096 终裁在库） | E-0096 已落库 ✓ | 装载序可执行面 + 真档哈希验收 |
| F-SAVE-READ | CSaveGame 读侧会话（E-0076 读会话对在库） | save.rs 在途刀落库 | 读档位流可解 + 写读回环 |
| F-WINDOW-PUMP | 消息泵+预滤+分发器落码（E-0087②/E-0094 预滤/分发器体在库） | window/wndproc 在途刀（E-0099）落库 | 泵循环可执行面（win32 门） |
| F-PREFS-APPLY | 偏好应用分发逐 id 语义（E-0036 未决；部分需 1 次 REA 补证） | 查库后按需投 job | 79 项应用分发面 |
| F-BOOT-CHAIN | 启动链链路级整合测试：壳→GameMain 契约（E-0033/34/35/39）+ 窗口（E-0078）串成进程内集成测试 | 全部已验证 ✓ | 链路集成测试（非成品入口，P4 前） |

## L2 阻塞面（列阻塞源，自动窗不得越级）

| 面 | 阻塞于 |
|---|---|
| 屏级逐事件号处理器语义（10+ 屏行） | F-EVT-SRC |
| CGlueMgr 运行时状态机/SetScreen 行为实现 | F-EVT-SRC + K1/K2 |
| S0 winit/wgpu 空循环（RENDER.md） | F-G1-TAIL + K1 |
| S1 BLP→纹理 quad | F-BLP-GL + S0 |
| S2 FDF 帧树渲染 | G2 + S0 |
| 动态行为取证批（音频时序/焦点链/载入时序/输入优先级） | K1/K2 |
| E-0099 尾项（wndproc/退出对） | 在途窗 |
| P2 对局内 matrix §3 立行（JASS VM/地图/HUD/镜头/规则——最大块） | K3（P0 收口判定） |
| MPQ 压缩槽 0x01/0x40/0x80 算法体转录 | K4（零样本口径裁决） |

## L3 渲染线

按 docs/RENDER.md 既有 G1-G4/S0-S3 执行，本档不重复定义；G1 准入=F-G1-TAIL 准出，K1 审定后 S0 解锁。

## 状态变更规则

- 面状态只有：自由 / 在途（认领块在案）/ 阻塞（列源）/ 完成（准出达成，索引行可查）。
- 本档由人工维护；自动窗唯一合法的本档写操作是「无」。完成判定以 EVIDENCE.md 索引行
  状态为准，不回改本档（面行保留，供后续验收复核）。
