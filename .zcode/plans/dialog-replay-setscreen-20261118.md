# 弹窗关闭回投接入 + SetScreen 生命周期对齐（2026-11-18，本窗 w19）

## 工作区

- 主树：D:/code/GameCode/war3rs（sentinel clean @98f1d85e）。
- worktree：`D:/code/GameCode/war3rs-w19`（detached @98f1d85e）+ testdata Junction 引主树。
- CARGO_TARGET_DIR：`D:/code/GameCode/war3rs-w19/target`。
- 基准核对：War3.exe `487622df…e0f2` / Game.dll `e04d1716…0c3a` 均与 EVIDENCE 一致（certutil 实测）。

## 目标

1. 任务一：把 `DIALOG-REPLAY-PENDING` 对应的已闭合环节（E-0272 刀二未决②销案）接入实际
   屏槽3事件分发；保留原版关闭序、宿主恢复、callback/flag 门与回投顺序。
2. 任务二：对照 FUN_6f2e6520 原始伪码（raw `out-20261111030014-e94b-event-pool-j9ox.json`
   复读）逐句补齐 SetScreen 生命周期与副作用顺序，替换既有「音频接线时序假设」。

## 消费证据（零新 REA job）

- E-0272 全部增补（刀二销案+刀三 kind 值域；raw e270b/e270j/e270n 复读，九关闭调用点
  xrefs={0x6f2965a5,0x6f2965c3,0x6f2965e0,0x6f297070,0x6f297656,0x6f297675,0x6f2db06f,
  0x6f2ee6c6,0x6f2eebf6} 与档一致）。
- E-0273 事实③（FUN_6f2e6520 全体）+ raw 复读（见下契约）。
- E-0246 事实②③（显示/关闭体；raw `ev-p1-popup-g-class-o55q.json` FUN_6f28db50 全文复读）。
- 关联：E-0008（SetScreen 状态机/描述符/音频槽表/特殊分支）、E-0029（描述符音频槽）、
  E-0063（SetScreen 20 调用点/EDX 辅助参恒 0）、E-0114/E-0120（MM/Options 槽3 case 表）、
  E-0121（延迟切屏 +0x250/+0x180）、E-0126（孪生响应体=网络事件通道，与弹窗回投分流）、
  E-0167（CEscMenu/Confirm 类面）、E-0174（键码门）。
- 槽3 分发读法直接证据：FUN_6f2d22f0（LMLoad 槽3）`switch(*(param_1+8))`（raw e270d）+
  FUN_6f296850（Options 槽3）同形（raw e63b）+ FUN_6f2d30c0（Title 槽3）`param+8==1`。

## 证据契约 A：弹窗关闭回投（任务一）

输入与前置状态：
- `show_war3_dialog(mode, text, kind_token, callback: Some(屏), …)`：原版 FUN_6f29e8f0 编序，
  `[0x5d]=p2?p1:0`（有 callback 才落令牌）、callback[0x5e] 换装、当前屏隐藏+[0x5f] 记录。
- 关闭 `close(payload@ECX, flag@EDX)`。

原版调用顺序/字段（FUN_6f28db50 raw 全文）：
1. 门：单例≠0 ∧（flag≠0 ∨ 可见门）。
2. 屏恢复（FUN_6f0ca020(0) 对象；[0x5f]==0→vt+0xd0 否则 vt+0xd4）→ 弹窗/子帧 vt+0xd0 隐 →
   FUN_6f09c6f0 → vt+0x20(0) → `[0x5b]=0/[0x5f]=1` → FUN_6f30ecd0。
3. **flag≠0 ∧ callback[0x5e]≠0**：staging 写 `{+0xc=单例, +0x8=[0x5d] 显示期保存令牌,
   +0x10=关闭位 ECX}` → `callback->vt+0xc(staging)`=屏槽3 直达 → refcount 收尾。
4. vt+0xd8(1) 销毁 → 单例=0。
5. 槽3 侧：`switch(*(event+8))`=保存令牌 ⇒ **回投 case = 显示期 kind 令牌，投给 callback
   屏（显示期钉定），非「关闭时当前屏」**；+0x10=关闭位 ECX（门控/注销载荷）。

预期输出与副作用：
- 有 callback ∧ flag≠0：恰一次 `dispatch_case(callback屏, 保存令牌, ECX载荷)`；业务 handler
  实际消费（如 MM case0→延迟写 4；MM case0x1c∧payload==1→延迟写 8）。
- 无 callback 或 flag=0：零 dispatch、零业务事件（打印 replayed=false 如实）。
- 二次 close：可见门拒（None），零回投。
- callback 执行切屏时：恢复先于回投（原版序），pump 用回投后状态，无陈旧宿主覆写。

键路（E-0272 事实③+刀三字节复译，勘正「无参关闭」=cdecl 渲染伪影）：
- FUN_6f297630：`event+0x10==0x201(回车)`→点击音 FUN_6f33b500+`close(ECX=[宿主+0x180],1)`；
  `==0x200(ESC)`→点击音+`close(ECX=[宿主+0x184],1)`。宿主类与 +0x184 域归属未钉（沿留），
  menuflow 以当前屏 delayed 域读数承载（缺省 0）。
- 三钮常量支（0x6f2965a5/c3/e0：{0,2,1}）为帧比较体（+0x194/+0x198/+0x19c=三 DialogButton
  帧，CDIALOG_WAR3_BINDS 同槽位）——**逐钮命名↔kind 绑定=装配期注入未闭（E-0246 未决⑤
  原样）**，只登记可追溯调用站，不做自然触发，不按常识填表。

测试用例（走实际运行链，非孤立 setter）：
1. 真·运行链：MM+装配→show(kind=0,callback=MM)→close(payload,1)→`Dispatched{2,0}`+
   DelayedWrite{2,4}（fire→槽3→case 动作全链）。
2. payload 透传：show(kind=0x1c)→close(payload=1,1)→MM case0x1c kind==1 支→延迟写 8。
3. 无 callback/flag=0：零 Dispatched。
4. 一次关闭一次回投：二次 close=None。
5. 回投切屏（Options case0x16）：恢复先于回投、current 正确、无重复派发。
6. 键路：显示期 Enter/ESC → 点击音 AudioCall+close(flag=1)。

未决边界：DialogButton 逐钮 kind 注入（装配期）；FUN_6f297630 宿主域归属；孪生响应体
（VR/LS case4/5，+0x14 分流）=网络事件通道非弹窗回投（E-0271），不在本刀。

## 证据契约 B：SetScreen 生命周期（任务二）

FUN_6f2e6520 原始伪码逐句（raw e94b；`piVar1[int*]` 索引×4=字节偏移：[0x60]=+0x180 当前屏
枚举、[0x61]=+0x184 屏对象、[0x67/68/69]=+0x19C/0x1A0/0x1A4）：

1. 守卫 `(EDX≠0)||(mgr+0x180≠目标)`，否则整体跳过（同屏非强制=no-op，零事件零音频）。
2. 离场旗 `_DAT_6fb662e8|=1`（位0=suspend 同步，既有模型口径）。
3. 旧屏对象在场：`+0x19C=0,+0x1A4=0,+0x1A0=0x11`→旧屏 vt+0xd8(1)→`+0x184=0`→`+0x180=0x11`。
4. mgr vt+0x18(1) 通知（槽6，语义未证=调用形状）。
5. 目标≠0xc → FUN_6f3392c0()+FUN_6f2c2720()（语义未证=调用形状；0xc=ScoreScreenFrame 跳过）。
6. `+0x180=目标`→工厂链 FUN_6f0909c0(0,0,0)→`+0x184=对象`。
7. 失败：`"Error, framedef for \"%s\" not found!"`（描述符标题）+FUN_6f18cb00+`+0x180=0x11`
   →return（**音频槽不到达**）。
8. 音频槽（工厂成功后）：描述符音频==-1→FUN_6f33d870（停）；否则 屏乐/循环帧名
   （0x6f97b980/984 表）版本化 `%s_V%d`（DAT_6fb592f0）→FUN_6f324ad0 查找：屏乐 NULL→
   FUN_6f33d870 停；非空→FUN_6f33b540(0xffffffff,0,0)；循环帧非空→FUN_6f2afb60→**早退
   （ROC/尾跳过）**。
9. ROC 特殊（目标 7∧DAT_6fb592f0==0）→FUN_6f214220(0)/FUN_6f209810/FUN_6f215210(0)。
10. 尾 FUN_6f2b4880()。

与现有实现差异（列差再补）：
- 旧 `switch_to`：无同屏守卫 no-op；无离场旗；无 +0x19C/0x1A0/0x1A4 三域清；无 mgr 通知；
  无 0xc 特殊分支形状；失败不落哨兵态；无 ROC/尾。
- 旧 `set_screen_with_audio`：音频=「离屏停(leave_screen)先于切屏+入屏后置」=2026-11-13
  显式假设（screens.rs 段头注记），E-0273 事实③收口后**证伪**——FUN_6f2e6520 体内无前置
  leave；音频槽=工厂成功后的单段目标屏槽处理（-1→停 / 有槽→查+播）。本刀按证序重排，
  删除前置 AudioLeft（变体与四处测试断言随刀更新，E-0126「SS 退场族停先于 SetScreen」
  =调用方侧序不受影响）。

模型承载（两步模型不变：装配面先 build_screen，set_screen 承载工厂成败）：
- 守卫/旗/三域清/卸载/哨兵/通知/特殊/目标写/失败态全部落事件序；
- 工厂失败=目标屏未构建（Err 路径）：**先完成旧屏卸载序再报错**（原版序），current 落
  None（0x11）；
- 音频：-1→`AudioDirector::stop_screen_music()`（FUN_6f33d870 停形状）；有槽→既有
  `enter_screen`（E-0129 ④⑤⑥ 转录）+查找 miss（NoVariant）补停；
- ROC 分支/尾/两特殊体=调用形状事件，语义沿留（DAT_6fb592f0 运行期值调用方承载）。

测试：同目标 no-op 零事件；旧屏在场/缺席两序；工厂失败态（current=None+错误事件+零音频）；
音频三支（-1 停/有槽入/查找 miss 停）；事件全序断言（守卫→旗→三域→卸载→哨兵→通知→
特殊→目标写→音频→尾）。

## 协作边界

- 本窗文件：menuflow/mouse.rs、menuflow/runtime.rs、glue/screenmgr.rs、glue/screenmgr/
  {route,tests}.rs、glue/pageflow.rs（Dialog 事件形状联动）、dialog/face.rs、audio.rs
  （新增 stop_screen_music 单方法）、glue/evtrt.rs（dispatch_case 文档）、
  tests/{dialog_replay_e0272.rs 新,screenmgr_ext_e0008.rs,screenmgr_bnet_e0118.rs,
  loading_vertical_e0212_e0121.rs,preview_runtime_e0008_e0094.rs,dialog_face_e0246.rs}、
  bin/menu_preview.rs（调用点联动）、证据档与 TRACKS。
- 不改：assemble/spritelayers（D 窗）、renderer/动画/字体/布局求值器、网络回调、Credits、
  Options 偏好→控件初值（未闭面不做）。

## 验证（收刀填实录）

- ./war3rs.ps1 test / build 实跑输出。
- 菜单预览特性编译+headless（README 口径）。

## 验证实录（收刀）

- `./war3rs.ps1 test`（worktree target，全量 workspace）：**258 套件 2570
  passed / 0 failed / 0 ignored**（两轮：修受影响断言后终轮全绿）。
- `./war3rs.ps1 build`：exit 0（release 1m33s）。
- 菜单预览特性：`cargo build --release -p war3 --features "render fontraster
  win32" --bin menu_preview` exit 0；`menu_preview --headless --frames 40
  --prefs-store memory` 实跑全链（Title→MM→Options→回 MM；新行
  SWITCH-LEAVE-FLAG/AUDIO-ENTERED 在案，final-current=2 正常收口）。
- 新增 tests/dialog_replay_e0272.rs 6/6（真档运行链验收）。
- `cargo test -p war3 --test evidence_index_format` 5/5（索引行守卫过）。
- rustfmt --edition 2021 触及文件 clean。

## 实际接通的行为链（与沿留区分）

已接通：显示（callback 屏钉定）→关闭（屏恢复先行→[0x5b]/[0x5f] 域→
flag∧callback 门）→staging{令牌,ECX 载荷}→callback 屏槽3 switch(+8)→case
动作（延迟写/切屏/SUSPEND）实消费；键路 ESC/回车（点击音+域透传关闭）；
SetScreen 全逐句序（守卫 no-op/旗/三域/卸载/哨兵/通知/特殊/工厂成败/音频槽
三支/ROC/尾）。
未闭合（显式沿留，不冒充）：DialogButton 逐钮 kind 注入（装配期）；E-0272
未决①③④⑤（Options 控件初值/搬运体销案后的运行期换装对象/EscMenuBackdrop
宿主字段/Confirm +0x194 初值）；FUN_6f297630 宿主类与 +0x184 归属；孪生响应
体=网络事件通道（E-0271）；E-0273 事实①②④⑤⑥⑦域未消费。

## 落 main 补记（事故与复验）

- **CAS 误落事故与修复**：首落时 main 已被三他窗提交推进（ce8b05ea/56b85e2f/
  37b73daf），本窗仍按旧基 98f1d85e 提交后直接 CAS——`update-ref` 只比预期值
  不查祖先，main 短暂指向非 37b73daf 后代（81a57530，他窗三提交被移出主线，
  窗口约 1 分钟）。修复=窗内 `git rebase 37b73daf`（EVIDENCE 索引行冲突按
  双方保留解：本刀 E-0272/0273 开发列更新+他窗 E-0275/0276 新行，271 行）→
  CAS 回 20395007，37b73daf 复入主线。**教训：CAS 前必须
  `git merge-base --is-ancestor <main> HEAD` 验祖先，非后代先 rebase。**
- 复验（合并后树 20395007，含他窗 E-0233 三精灵层/E-0275/E-0276）：
  `cargo check --all-targets` 0 错；`./war3rs.ps1 test` 全量 **2576 passed/
  0 failed**（他窗 +6）；main=20395007。
