# 计划：JASS native 扩展刀——config/main 体面消费（2026-11-16 写码窗）

## 目标

从现有 Unsupported native 清单中选择证据最完整的一批（=E-0211 增补U 的
config/main 体面 13 体 callee 链），完成参数、返回值、句柄和错误码；接入
地图状态（对象数据域）、玩家句柄、镜头（camera bounds/margin）、Timer/
触发器既有域；未知 native 保持结构化 Unsupported（禁静默 0 槽、禁空桩标完成）。

用户令（2026-11-16）：只修改 `jass`、`script_runtime`、`tick_exec`、
`trigger_host` 和测试。不动 stream_vm/trigger_events/boot/compiler（非白名单）
与他窗文件（assetflow/entity_store 在途）。

## 查库结论（先查库后取证→补录 job→登记）

- **在库（零新取证可消费）**：
  - E-0211 增补U（e0211u-config-main-decomp.txt 13 体+e0211u-asm-ambig raw）：
    SetMapName 0x6f1f5f20/SetMapDescription 0x6f1f5e90 同形双体（asm：
    ECX=串 id→FUN_6f1fba20→[host+0x30] 地图信息对象 +0x4/+0x10 经
    FUN_6f051310 RCString 拷贝 setter）；SetPlayers 0x6f1f64a0=host+0x44
    dword 直写；SetGamePlacement 0x6f1f56a0=地图信息对象+0x48 byte 直写；
    GetCameraMargin 0x6f1e1a20=四臂跳表@0x6f1e1a74 读四静态全局
    {0x6f967050/0x6f967068/0x6f967070/0x6f967074}→FUN_6f02a380(ECX=0x6f967058,
    push 0)→int×[0x6f95d80c]；SetDayNightModels 0x6f1f4940=FUN_6f34f3a0(1,0)
    游戏对象门→[+0x3bc]→FUN_6f366f10(day,night)；SetMapMusic 0x6f1f5ef0=
    asm 消歧 random≠0→CMOVNZ fadeRate=-1→FUN_6f0516f0→JMP FUN_6f33ce60；
    Player 0x6f1f1e70=FUN_6f1c3330(玩家槽表)→FUN_6f1c3200→FUN_6f2651d0(obj,0)。
  - E-0213（e0213-camera.txt）：FUN_6f1c3330 体=`*(in_ECX+0x58+param_1*4)`
    （玩家槽表读，无门）；SetCameraBounds callee 链=FUN_6f34f3a0(CGameUI
    getter)→FUN_6f34da20([ecx+0x254] 单字段 getter，E-0184 同值双证)→
    FUN_6f345420 bounds 方法体（四角 FUN_6f347ae0 变换+min/max 折叠存
    +0x4cc..+0x4d8+变换后四角 +0x550..+0x56c+FUN_6f347b80/FUN_6f1a85a0
    矩阵族写 +0x528..+0x54c）；FUN_6f3913b0（0x3c0 门体重排）体在档。
  - E-0129（e0129-audio 事实④）：FUN_6f33ce60=FUN_6f33b540 屏乐链内体
    （FUN_6f320590+Ordinal_501("Music") 设域→变体枚举→随机/模选→播放）。
  - E-0211 增补R：FUN_6f051310=RCString 引用赋值拷贝（refcount+1 接管）。
  - E-0211 增补M §1/§2：FUN_6f1c3200=句柄表 getter、FUN_6f2651d0(obj,type)
    =句柄注册（句柄值=对象身份，GetHandleId 恒等）。
- **语料**：Booty Bay war3map.j（21075B/556 行，war3.mpq (2)BootyBay.w3m）
  config 序=SetMapName("TRIGSTR_003")→SetMapDescription("TRIGSTR_005")→
  SetPlayers(2)→SetTeams(2)→SetGamePlacement(MAP_PLACEMENT_TEAMS_TOGETHER)→
  DefineStartLocation×2→InitCustomPlayerSlots→SetPlayerSlotAvailable
  （**不在 1291 表**=负观察族）；main 序=SetCameraBounds(GetCameraMargin×8)→
  SetDayNightModels→SetAmbientDaySound（**不在 1291 表**）→…→SetMapMusic。
- **空洞（补录 job-e0211v，写码窗补录例外）**：FUN_6f1cbb20（SetTeams
  转发体）/FUN_6f1cd480（DefineStartLocation 转发体）/FUN_6f366f10/
  FUN_6f33ce60/FUN_6f02a380/FUN_6f1fba20/FUN_6f1c3200/FUN_6f2651d0/
  FUN_6f347ae0/FUN_6f34f3a0/FUN_6f34da20 十一体 batch_decompile +
  SetPlayers/SetTeams/SetGamePlacement/DefineStartLocation/Player 五体
  read_bytes（操作数消歧）+0x6f967050 带 0x40B（GetCameraMargin 四全局）+
  跳表 0x6f1e1a74×0x10B+0x6f95d80c×4B（×128.0 常量）。

## 刀面

1. **tick_exec native 桥 config/main 族**（证据闭合者实现，参数/返回值/
   句柄/错误码按体面）：
   - SetMapName/SetMapDescription：地图信息域（DAT_6fbe4238 宿主产品面）
     name/description=串 id（RCString 节点身份承载）。
   - SetPlayers：host+0x44=值；SetTeams：FUN_6f1cbb20 体面（job 后定）。
   - SetGamePlacement：地图信息对象+0x48=byte。
   - DefineStartLocation(IRR)：FUN_6f1cd480 体面（job 后定）。
   - Player(I)：玩家槽表→FUN_6f2651d0 句柄注册=稳定句柄（同槽幂等）。
   - SetCameraBounds(RRRRRRRRR…8)：FUN_6f345420 体面（变换 job 后定）。
   - GetCameraMargin(I)R：四臂+全局值+×128.0（job 后定）。
   - SetDayNightModels(SS)/SetMapMusic(SBI)：FUN_6f366f10/FUN_6f33ce60
     体面（job 后定；SetMapMusic random≠0→fade=-1 CMOVNZ 已 asm 证）。
2. **测试**：jass_tick_exec 增批（体面锚对合+参数/返回/句柄/幂等）；
   world_entry_script 真档 e2e 钉值升级（config 新停点=SetPlayerStartLocation@
   0x6f1f6300〔Player(0) 先解析〕；main 新停点=SetAmbientDaySound=
   NativeUnknown〔不在 1291 表〕）+真实 war3map.j 片段回归（config 序
   字面片段直编译执行）。
3. **登记**：docs/evidence/e0211.md 增补V（job 产物+哈希+事实面）+
   EVIDENCE.md 索引行增补+TRACKS.md 联动。

## 未决项（消费中发现→补录循环）

- 增补U 未决①-⑧中：⑦SetDayNightModels FUN_6f366f10/SetMapMusic
  FUN_6f33ce60 体面=本刀补录；⑧组操作族全 Unsupported 沿守。
- FUN_6f347b80/FUN_6f1a85a0（bounds 方法矩阵族下游）视 job 结果定界。
- SetPlayerSlotAvailable/SetAmbientDaySound(Night) 不在 1291 表（负观察
  在档）——不造面。

## 验证口径

冻结 worktree（D:/code/GameCode/war3rs-wt-blade @HEAD，主树他窗
entity_store 在途破 lib 不代修）单变量：触及套件+jass 域回归+check+fmt；
全量归收班。`./war3rs.ps1 test` 台账口径（本窗主树 lib 被他窗挡=冻结树
等价实锔在档）。

## 执行记录（收刀）

- **取证（补录循环，零冷桥）**：job-e0211v（11 体 batch_decompile+8 read_bytes）+跟投
  （FUN_6f347b80/6f6d0fa0/6f6d0ca0+SetTeams 24B）+微投（0x6f950d90 空/DAT_6fb696f8=π/2）
  ——raw×4+摘要入库；首投 19 调用全 target_unavailable（--warm 返回后 Ghidra 会话未
  open 的冷启动竞速）如实记档，open_binary 后重投全 ok。
- **语料勘正两则（真档钉值产出）**：MAP_PLACEMENT_TEAMS_TOGETHER=ConvertPlacement(3)
  （common.j 246 行原文，非 1）；SetAmbientDaySound/SetAmbientNightSound=blizzard.j
  **包装函数非 native**（其名不在 1291 表的负观察成立但非停点）——main 新停点=
  CreateMIDISound@0x6f1de400（BJ 函数内首个表内 native）。
- **落码**：tick_exec.rs——PLAYER_HANDLE_BASE+MapHostState（players/teams/placement/
  name_id/description_id/start_locations）+CameraMarginsPrefs（margin() 四臂/default×128.0）
  +PresentationState（day/night/music{fade_bits CMOVNZ 两态}/camera_bounds[8]）
  +game_ui_alive 显式输入（FUN_6f34f3a0(1,0) 零门）+try_call 十一名臂
  +TickExecDomain::string_text（字面量域 symtab/运行期域串堆——StreamVm 私有同形公共化）。
- **实现范围红线**：SetCameraBounds=8 输入记录面（四角变换=运行期角度矩阵
  FUN_6f347b80〔π/2−θ〕静态不可折算=沿留锚注记）；SetDayNightModels=串 id 记录面
  （光照回调族 FUN_6f36ea90/6f362650 体未取）；SetMapMusic=记录面
  （FUN_6f33ce60 DAT_6fbe5d80 直写+播放链 E-0129 域）；SetMapName=实参串 id 原样
  （TRIGSTR→wts 解析链 FUN_6f6d0fa0/0ca0/6f6cc7c0 归 mapload 串表面=白名单外）；
  未知 native 全结构化 Unsupported 沿守（SetPlayerStartLocation@0x6f1f6300 结构化停
  /SetPlayerSlotAvailable 不在表 anchor=0/组操作族 fn_va 透出）。
- **多窗实录**：主树 tick_exec 增补V 编辑一度被同文件他窗（触发器事件源班）整存
  覆写——转冻结 worktree（HEAD 基线+testdata Junction）单变量开发验证；他窗提交
  （94c4deb9/13ee046a/ca44c74f/b8dddfa6 四刀）落地后四块 python 锚点合并回主树
  （journal 特征保留零冲突）；主树复验同绿。
- **验证（实际输出）**：主树 `cargo check -p war3 --lib` 绿（本刀文件零警告）；
  jass_tick_exec_e0211_e0231 **13/13**（新 3：真档 config 片段停点+宿主域逐字段+
  串 id 文本；真档 main 片段全量至完成+偏好臂×128.0 参计算+CMOVNZ 两态；Player
  幂等+四臂/default+byte 承载+结构化守卫）+world_entry_script_e0231 **8/8**
  （config 停点升级 SetPlayerStartLocation@0x6f1f6300+宿主域钉值 placement=3；
  bin 钉值 main stop CreateMIDISound@0x6f1de400）；域回归 12 套件 146 测全绿
  （jass_compiler 30/jass_stream 19/jass_runtime 14/jass 7/jass_trigger 5/
  trigger_events 10/trigger_journal 5/tick_runtime 25/world_entry 10/
  dialog_jass_corpus 5/evidence_index 5/input_stamped_tickread 11）；
  rustfmt 三叶 clean；冻结树同口径先行全绿（146+21）。
- **沿留**：e0211v 摘要 §未决五则（相机变换运行期族 FUN_6f045740/6f1a93f0/6f1a8140、
  wts 表域 FUN_6f6cc7c0+装载方、DNC 回调族、SetTeams 容器族三体、FUN_6f1c35b0）；
  增补U 未决⑧ 组操作族全 Unsupported 沿守；config 停点后续面=SetPlayerStartLocation
  体（下一取证候选）。
