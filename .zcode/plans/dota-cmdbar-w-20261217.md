# DOTA-CMDBAR-W 任务记录（2026-12-17·battle 台账 R467·续棒写码窗＝tr-battle 可写刀第一件）

## 目标

续棒令：tr-battle 可写刀行（79fb6e1c 重建·对局界面三件未消费写码件）取第一件未消费写码件＝**①命令卡产品接线＋装配骨架**（E-0333 增补 CMD-BAR-EV2–7〔R423–R428 五环全钉〕；R348 纯核 cmdbar_bind/cmdbar_icon/simple_button 在 game_hud 零消费方）。纯消费零 REA job。

## 查库（未消费面核实）

- `git grep cmdbar` crates/＝引用面仅 game_hud.rs（mod 声明）/upper_buttonbar.rs/两测试件——**game_hud 内消费方零命中**＝可写刀行①空洞成立（②③留给姊妹续棒窗）。
- 证据面全在档引用不重证：e0333.md 增补 CMD-BAR-EV2（R423 vt 基 0x6f990030/ctor 链）/EV3（R424 ctor 396B·12 格循环 3 行×4 列·CCommandButton ctor）/EV4（R425 pow2 定性作废＋触发时机=拾取/拖选按需·宿主 E8 callers 恰 10 站）/EV5（R426 总控 5252B 七相位·P4 段界 0x6f36616a..0x6f366440·agent 引用计数×3）/EV6（R427 sink 有序表插入 139B·24B 条目·计数≤2 顺序/＞2 二分·容量保证 delta 形·脏计数 inc/dec 对）/EV7（R428 脏计数三原语＋帧侧四消费站＝**装配驱动链五环全钉**）。

## 实现范围

1. **新件 `crates/war3/src/game_hud/cmdbar_assembly.rs`**：①ctor 装配 journal（`assemble_command_bar`＝EV3 逐站：基构造/vt 装载/双子对象/网格布局(3,4)/锚面族三条/12 键（外环 esi 列 0..4×内环 edi 行 0..3·分配序 push {0,0x16c,PDB tag,0x1b8}→分配站 0x6f37fd83→按钮 ctor→[btn+0x90]=0→挂父站 0x6f37fdc5）＋尾门/惰建代理）；②总控分相位骨架（`master_control_phases`＝P1..P7 相位锚＋P4 agent 纪律 journal 获取→sink 写→释放×3）；③sink 有序状态表（`SinkStateTable`＝EV6 逐句模型：`ensure_capacity` 独立面（EV6 FUN_6f364ef0(0,1) 字面·零 delta 早退 ret 8 防御形）＋`insert`＝容量保证与插入同调用（引擎形）＋计数≤2 顺序/＞2 二分（24B 条目 6 dword 字节块·键序闭包显式输入——比较器全形沿留）；**capacity=显式语义域**（引擎 [+0x18]——Vec::capacity 是 allocator 域非语义承载）；**扩容策略未取证＝最小保证承载（len+delta）**）；④面板脏计数（`PanelDirty`＝EV7 三原语 inc/dec/is_dirty·[CGameUI+0x288]·**is_dirty 只读不清**——消费后清零站未取证）；⑤帧侧消费轮询（`poll_and_rebuild`＝is_dirty 真才 12 键重算——**纯核消费接线**：每键消费 `cmdbar_bind::CmdButtonBinding::bind`（R337 绑定判据）＋`cmdbar_icon::load_chain`（图标装载链）＝R348 时代「纯核零消费方」翻面；按钮内容写边=显式输入——四消费体体级沿留）。
2. **`cmdbar_icon.rs`**：`IconLoadInputs` derive 加 `Default`（套件数组初始化需要；行为零变化）。
3. **`game_hud.rs`**：+1 mod 行（python 字节级 CRLF 保形插入）。
4. **新套件 `tests/battle_hud_cmdbar_assembly_r467.rs`** 5 测：S0 摘要 sha 锚（EV5/6/7 三摘要·**git show HEAD blob 权威面读**——盘面三摘要停留 skip-worktree 陈旧基＝sha 不符＝自检红两轮定谳）；S1 ctor 12 键 journal 钉值；S2 相位骨架＋P4 纪律＋触发时机 10 站；S3 sink 表行为向量（delta=1 形＝每插 GrowThenInsert 包裹〔容量最小保证〕·顺序/二分门两支）；S4 脏计数＋轮询端到端（bind Applied/图标 Bound·Skipped 两形＋is_dirty 只读不清）。

## 未决项

- 四帧侧消费体（FUN_6f4a12b0/6f4af640/6f528cb0/6f570190）体级＝消费侧转录批沿留（EV7 沿留①）；sink 条目 24B 字段语义/三 sink 业务名/比较器全形（EV6 沿留②③）；总控相位内业逐段（EV5 沿留①）；FUN_6f35a010 共享重算触发器体；消费后清零站（本刀如实注记 is_dirty 只读）。
- 可写刀②③（HUD 显隐四态发射门/小地图点击 NormBox·m72c 真供给）＝姊妹续棒窗按序取。

## 验证结果（实际输出）

- `cargo check -p war3` EXIT=0。
- 新套件 `battle_hud_cmdbar_assembly_r467`：**test result: ok. 5 passed; 0 failed**（EXIT=0）。
- 同域回归：`battle_hud_e0333` 30/0、`battle_hud_e0333m` 16/0、`battle_hud_e0333n` 9/0 全 EXIT=0；lib 内建（`cargo test --workspace --lib game_hud::cmdbar`）3/0 EXIT=0。
- rustfmt --edition 2021 --check（三触及件）CLEAN。
- 自检红四轮（机器读数为准·钉值零改动）：①套件缺 hex 助手＋IconLoadInputs 无 Default（补 derive·零行为）②sink 模型 CapacityGrow 分支早退＝容量保证与插入断开（改引擎单调用形 GrowThenInsert）③delta=0 序列全早退（EV6 P4 写入形恒 delta=1＝FUN_6f364ef0(0,1) 字面定谳·容量改显式语义域＋最小保证承载）④assert 消息 `{Sequential}` 花括号被当格式参数（记忆在档坑·改无花括号消息）＋box patterns 已从 rustc 1.100 移除（matches! 守卫形）＋摘要盘面 sha 不符（skip-worktree 陈旧基＝改 HEAD blob 权威面读）。
- **全量未跑（多窗口令）**。

## 对账与取号

- 初 fetch 后 HEAD=origin/main=2a2af67c（台账末节现读 R464）＝初取 **R465**；班中重 fetch 姊妹窗续棒两笔先落库＝R465（0ec9a121 BATTLE-CAPCHK-EV＝R463 沿留①② 容量检查核）＋R466（8cff3f67 BATTLE-RESERVE-EV＝R465 沿留① 缓冲区 reserve/commit 核）＝**撞号让号改取 R467**（全量改号回放·两笔均池域取证面与本刀命令卡面零交集）。台账末节现读 R466，本窗取 R467。tr-battle 可写刀行现读（79fb6e1c 重建行）三件均标未消费，本刀取①。
- 盘面 M 件＝他窗在途/BLOBFILE 伪影零触碰；共享档增量全走 HEAD blob 真身构造（BLOBFILE·显式 --base·提交前重 fetch）。
