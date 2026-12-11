# MENU-FOCUS5-W 任务记录（菜单线纯消费写码窗，2026-12-11，台账 R186）

## 目标

消费 MENU-EV16（R182 增补十，d66eb8f6）定谳面可落码部分＝R182 沿留「产品接线提示」三面清账：①环构建五路模型落码（产品 menuflow 焦点环按证据五路对齐）；②按钮焦点面落码（焦点接受闭环＋自动失焦门；证据不足面缺席登记）；③Shift 销案核转（产品侧 Shift+Tab 臂无反向遍历维持确认）。

## 对账结论

- 开窗实读台账末节 R182（MENU-EV16）；班中并行窗落库 R183（POPUP-TITLE-X）/R184（POPUP-BGX）/R185（LAN-START-W）——**本窗让号顺延实取 R186**（R185 落库先于本窗收刀，号位史：开工末节 R182 备号 R183→班中三次被落号→终认 R186）。
- 基准哈希动前 certutil 实跑一致：War3.exe `487622df…5e0f2`／Game.dll `e04d1716…0c3a`。
- 证据对账＝e0325.md 增补十（事实㉟–㊴＋沿留六项）＋`evidence/summaries/e0325l-tabring-ev.txt`（52 PASS，sha256 `e5e3c1b5…441480` 本机复算一致）＋R177–R181 台账节与消费注记十核未被消费面。
- 语料机械提取（仓内 `fdf::parse` 同源探针，跑毕即删不入仓）：menuflow 屏域 12 档 TabFocusNext **50 对**全量脱出；每屏裸名零冲突；**表序勘正＝按语料声明序**（屏 4 CancelPanel 行先于 MainPanel 链、屏 8 Create 行先于 Load 行）；屏 4 环＝11 对闭链＝**11 帧**（旧注「十二帧」勘正）。
- 零 REA job（查库命中即引）；零 War3.exe 启动/attach；零运行期探针；零视觉判读。

## 消费取舍清单

| 面 | 判定 | 落点 |
|---|---|---|
| 路①slot55 尾成对建环 | 登记不造（逐屏绑定序帧名＝沿留4） | tabnav.rs 档头判定 |
| 路②apply 注册记录解析 | 消费＝TAB_RING_EDGES 50 对 | tabnav.rs |
| 路③TabFocusPush 装上下文 | 声明面维持（运行期时序＝增补七沿留4/5） | TAB_FOCUS_PUSH_HOSTS R179 原样 |
| 路④槽26 拆除重建/环首搬移 | 拆除登记不造；搬移支＝R178 初始激活承载＋walk 纯核 | tabnav.rs walk_declared_ring |
| 路⑤快捷键注册支 | 登记面（快捷键表域） | tabnav.rs 档头判定 |
| 环步进移交/查不得自拒 | 消费＝tab_ring_step | runtime.rs |
| 按钮焦点接受闭环 | 消费＝focus_frame 槽＋accept/defocus＋dance accept 侧 | runtime.rs/mouse.rs |
| slot66 状态索引选择器 | 纯核转录＋登记不接线（纹理槽位名＝沿留3） | tabnav.rs button_state_index |
| 自动失焦门 | 纯核转录＋登记不接线（无活使能状态机） | tabnav.rs auto_unfocus_on_disable |
| 0x40090068 fire | 契约注记（观察者未登记） | tabnav.rs/runtime.rs 注记 |
| Shift 销案 | 门移除 Shift 位（事实㊴）；ctrl/alt 互斥门工程声明维持 | runtime.rs feed_face |
| 三类改派路承载 | 维持（屏 3 Slider blur 对合槽不写；屏 11 三类零写） | mouse.rs dance_control_focus |

## 证据契约（机械钉值）

- `TAB_RING_EDGES`＝原始 FDF `TabFocusNext` 属性 50 对逐行转录（声明序）；`menu_tabring_e0325` T1 以库内同源 `fdf::parse` 对语料逐屏全表机械对合——期望值＝原始文件，绝不取自实现输出。
- `button_state_index`/`auto_unfocus_on_disable`＝摘要 §D 行（D5/D8/D9）机械摘取＋位形手算（T4 九向量）。
- 行为期望＝增补九事实㉜㉞（环步进/查不得自拒）＋事实㊳（接受/失焦通知链）＋事实㊴（Shift+Tab≡Tab）＋E-0061 移交模型。

## 实现范围

1. `menuflow/tabnav.rs`（整形重写）：五路契约档头＋`TAB_RING_EDGES` 50 对＋`ring_next`/`ring_is_member`/`walk_declared_ring`＋`button_state_index`/`auto_unfocus_on_disable` 纯核；EDITBOX_TAB_NEXT/TAB_FOCUS_PUSH_HOSTS R179 原样保留（pub 可见化供集成套件消费）。
2. `menuflow/runtime.rs`：`focus_frame` 槽＋`current_focus_frame`/`defocus_all`/`accept_ring_target`/`tab_ring_step`（R179 `tab_handover_editbox` 升级）＋feed_face Tab 门 Shift 位移除。
3. `menuflow/mouse.rs`：`dance_control_focus` 舞步 accept 侧单点（屏 3/4/8 既落 blur＋三类外槽接受；屏 11 支新承载＝blur＋槽接受；三类分流）。
4. `menuflow/assemble.rs`：Default `focus_frame: None`。
5. 套件：新 `tests/menu_tabring_e0325.rs` 6 测＋新 `menuflow/mouse/focus5_tests.rs` 5 测＋focus4_tests T5–T8 升级（T7 Shift+Tab 换面＝事实㊴；T6 二次 Tab 环步进面；T8 自拒注记＋槽零写断言）＋档头契约升级。

## 验证结果（定向；**全量未跑（多窗口令 2026-12-05）**）

- `menu_tabring_e0325` **6/6**（默认＋fontraster 双档同绿）。
- lib `menuflow::` 默认档 **131/131**（R181 基数 126＋5 账合）；fontraster 档 **138/138**；lib `menuflow::mouse::` fontraster 42/42。
- 外部十一套件：chat_hist 12／lan 8／lan_ingame 5／lan_subscreen 19／lmcreate 6／options_widgets 7／teamsetup 6／editbox_caret 8／scrollbar_e0325h 6／scrollbar_ev12 7／input_scrollbar 4＝全绿。
- `cargo check -p war3 --features render,fontraster --lib --bin menu_preview` EXIT=0（1 告警＝HEAD 基线 prmaps_patrol.rs erefs，零新警）。
- 触及七件 rustfmt 幂等＋行尾守恒：tabnav/focus4_tests/focus5_tests/menu_tabring_e0325 纯 LF；runtime/mouse/assemble 纯 CRLF 守恒（**runtime.rs rustfmt 重写翻 LF＝坑族第二起，wstage-eol-guard 配方复原**：LF→CRLF 全量重写后 rustfmt --check 幂等、fmt-check OK）。
- 班中修正实录（自检红先核自己钉值）：T1 首跑红＝表序未按语料声明序（屏 4/屏 8 行序重排后对合）；sha256 消息排程笔误（消息表 w[i] 式多加 w[i-15] 项）对照既有套件正身修正；walk 期望勘正＝闭链返回序含首元不含重复尾元（12 帧环→11 元素）；tabnav 表内 `///` 注记落表达式内＝unused_doc_comment 警告改普通注释。

## 缺席面（登记不造/沿留）

slot55 默认环边逐屏帧名（沿留4）；环走查激活谓词 `(+0xb0)&3==0`（产品全环可激活承载）；0x40090068 观察者域；slot66 0x64..0x67 纹理槽位名与位语义名（沿留3＝焦点可见效应不接线）；三类改派路查得臂落点帧身份（R181 沿留）；屏 12 SaveReplay 环编辑框成员（屏 12 无焦点承载域）；ctrl/alt 两域互斥门（跨域关系未取证域）；自动失焦门接线入口（按钮使能状态机建模后）；屏 9/10 Default 帧按钮初始激活焦点面（无承载域维持）。

## 未决项与移交

- 他窗在途：`evidence/parsers/probe_e0325m_focusres_ev.py`（未跟踪）＝焦点域取证窗在途件零触碰零卷入；cornerseq.rs/maplist.rs（外部菜单窗）、render/frameui/editbox.rs（用户窗）M 避让。
- R185 LAN-START-W 班中落库 runtime.rs（HEAD blob 手术）——本窗收刀核 `git diff HEAD -- runtime.rs` 恰四 hunk 全为焦点域增量、其交接块（play_handoff/PLAY-REQUEST-REGISTERED）工作树在场零回退＝零卷入核毕（提交走共享 index 前哨兵 `--fix`＋`window_stage.py commit` 仅本窗文件）。
- 产品接线提示：焦点可见效应（槽66→纹理槽 0x64 焦点组合）待沿留3 纹理槽位名取证后接线；自动失焦门待按钮使能状态机面。
