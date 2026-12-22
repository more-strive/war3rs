//! war3.exe 完整还原——P0 骨架。
//!
//! 行为代码必须先有证据契约（docs/EVIDENCE.md）；当前实现为对原始文件/归档的解析，
//! 测试即证据检查（AGENTS.md）：`mpq`（归档）、`fdf`（UI 定义）、`pe`（PE 段表/数据目录换算）、
//! `imports`（序号导入→提供方导出归属）、
//! `input_ring`（主链输入环：帧间输入采集×逐帧 drain×FrameInput 装配——
//! 归一化单一源=game_input::source 零新语义，不镜像引擎诊断环），`prefs`（CPreferencesWar3 静态偏好表）、
//! `glue`（CGlueMgr 屏幕/音频静态表 + E-0090 屏幕族五面：构建器/vtable/覆写/
//! SetScreen 调用点/CGlueMgr 57 槽）、`dialog`（glue 通用对话框族静态面：两大分组
//! RTTI/vtable 注册表 + 生成器对）、`frametype`（帧类型→工厂注册表 + 派生类型表）、
//! `rtti`（MSVC RTTI/vtable 静态读取）、`storm`（Storm.dll 序号语义表）、
//! `loader`（War3.exe → Game.dll 动态装载链）、`gamemain`（Game.dll 唯一导出入口的结构读数）、
//! `loadsrc`（装载序剩余三支：质量三态覆盖档重开决策 × teen 分支/名表 12 槽 ×
//! 版本门闸序与 startupstrings 失败面 + Storm 回调对常量）、
//! `mapload`（地图装载链数据面：HM3W 容器 × 内嵌 MPQ 偏移开档 ×
//! war3map.* 格式头族〔w3e/w3i 版本门/doo/wpm/对象族〕× 24 名探查表 ×
//! 8 扩展名校验集 × 装载序静态契约锚）、
//! `boot`（入口门控体 `0x27fb0` 的启动流程 + Storm 命令行选项族）、
//! `uidref`（FDF 语料的 UI 资源引用闭包 + 归档在档性判定）、
//! `blp`（BLP1 头布局 + 双路 mip 解码）、
//! `framedef`（帧定义体系静态五面：注册表工厂 × 分配包装 × INHERITS 施加树 × 属性派发 × 属性名映射）、
//! `profile`（ProfileInternal 文法层：bnserver/realms profile 解析 + AUGATEWAY 网关提取）、
//! `save`（存档线静态面+校验层：四层类链虚表 × zlib 会话契约 × crc32 × 8B 块头 × 文件偏移游标）、
//! `font`（字体装载序：SIMPLEFONTSTRINGREGHASH/TSExplicitList\<SIMPLEFONT\> 注册表面 ×
//! war3skins 消费面 × FRIZQT 回退链 × 名字→文件绑定缺位显式表达）、
//! `frame_driver`（主链帧驱动：headless 确定性持续帧驱动器——FrameInput×
//! 固定序五步〔输入采集→命令泵→世界单泵→HUD 面→RenderFrame 通知〕×
//! FrameReport 逐帧 journal；WaitWorld 恒不映射 Live、Pending 不空转）。
//! `assetreg`（渲染资产链：版本化名注册表 × 双池分配器 × intern/负缓存 ×
//! cinematic 请求对象链静态契约 + §⑧ 运行期对象模型）、
//! `assetflow`（资产链接入：mpq 内容源 × 版本化名解析 × war3skins 内容安装 ×
//! BLP 解码像素输出面）、
//! `devchain`（渲染设备链：总装/重启/释放 × 后端选择器 × 偏好→模式最近邻
//! 匹配 × GDI/D3D9 双源枚举 × GL 能力四 needle × 模式缓存 × 清屏色）、
//! `replay`（录像 .w3g 容器读侧：头字段表 × 头校验窗 × 块目录 fold16
//! 双 crc16 × zlib 展开 × E-0039 魔数门复算）。
//! `camstate`（镜头与对局状态静态契约：Camera native 注册表 × 域 id/序 ×
//! 默认镜头档常量 × 平移事件键链 × 暂停命令对 × 玩家表/状态域/判别族）。
//! `netcmd`（单位操作命令域：70 命令码全表 × 泵 68 分支 × wire 载荷原语序 ×
//! 实时门 × 发送侧六带契约）。
//! `hudframes`（对局 HUD 帧族：39 类注册表 × 槽数四族分层 × 槽3 四组共享面 ×
//! 39 名↔FDF 生效档映射）。
//! `jass`（JASS 注册体系：注册站双块形态 × 分发表节点 × 返回型码映射 ×
//! VM/编译器/触发器带锚）。
//! `game_session`（P2 纵向·窗 2 最小会话链：地图装载 → GameSession 初始化 →
//! 退出回 Glue；mapload 数据面 × glue::ingame 相位机接线，运行期未知面
//! 显式 Pending/Unsupported）。
//! `script_runtime`（JASS 最小脚本运行闭环：war3map.j 读取 × 机械扫描 ×
//! native 查询三态/调用分派〔唯一体级实现=GetHandleId 恒等〕× 结构化
//! Unsupported × 会话单次调用记录——非完整 VM，编译器内环/执行器带沿留）。
//! `objdata`（对象数据装载链静态契约：选择器宿主 FUN_6f17c020 × 消费端
//! 22 站 × HDBFIELD/HDBENTRY 命名索引 × 描述符表七槽 × 七数据库标准带 ×
//! 地图侧走查链/消费环 × 六图 war3map.<ext> 在档矩阵——与 `slk` 格式翼零交集）。
//! `slk`（SLK/Database 对象数据域文本翼：ID;PWXL;N;E 头门状态机 ×
//! B/C/F/E 记录分发 × 0x61 列 stride 单元格矩阵（行动态扩容） × .db
//! 二进制读侧 'S' 重定基——文本侧类型标签写侧未证不伪造，词法形态承载）。
//! `game_hud`（P2 纵向·HUD 首帧结构接线：GameSession→hud_snapshot × FDF 域
//! 27 档装载 × 39 名 FrameTree/FrameArena 绑定 × ConsoleUI 单成员发射集
//! DrawList+结构化统计；发射集全集=未决沿留 E-0193）。
//! `netsession`（CNetSession 游戏状态机：SetGameState 转移表全表 × PDB 状态名 ×
//! 九转移站〔开跑/暂停/恢复/存档暂停/存档完成/复位等〕× per-player 记录域）。
//! `worldclock`（世界时钟泵 FUN_6f30ff00：走时门/首帧门 × 速度七档 × 预算累加
//! cap 4000 × 25ms turn×5ms 子步 GameTick 派发 × 三事件键族 × 速率档写方）。
//! `worldstart`（世界初始化序 FUN_6f1c5bb0 十三段+尾四体：callee VA 锚表 ×
//! 进度位形 × build 三门 × GameObject/SessionState 状态域 × 结构化失败面）。
//! `session_runtime`（CNetSession 玩家记录表持有者：env==表基址别名关系 ×
//! 槽位站选址包装 × 本机槽 [env+0x610] 承载）。
//! `world_runtime`（世界运行时装配：持有 game/clock/session × advance 别名同步 ×
//! WaitWorld→WorldInitialized→Playing/Paused 相位投影 × 分母零显式拒绝 ×
//! `drive_tick` 正式帧驱动〔别名桥单一源：经 tick_runtime 单一泵〕——
//! 不自驱，无自主世界更新）。
//! `tick_runtime`（世界 tick 消费链：时钟泵驱动 × 会话站包装 × 暂停旗标层 ×
//! journal 可审计链 × HUD 刷新通知〔宿主契约面〕）。
//! `cmd_observer`（观察者→暂停/恢复站分发体 FUN_6f354240：逐分支纯决策 ×
//! 泵观察者成员收集器——E-0231 事实L 解禁，站体施加=world_entry 帧尾）。
//! `world_events`（世界事件消费方登记档：Closed/Pending/Unsupported 三态静态
//! 清单——Pending/Unsupported 不提供可执行钩，防空钩伪装消费）。
//! `world_entities`/`entity_store`（世界实体模型：对象表/放置两路径两段门 ×
//! 模板共享 × 实体仓查询面——零行为静态审计对象）。
//! `world_prelude`（对局前置快照：地图/尺寸〔w3e 单一源〕/镜头初值/实体/输入链
//! 五面装配——世界初始化前的静态审计面，实体快照≠可操作单位）。
//! `runtime_host`（render 门：自产运行入口宿主——菜单 Play 边沿→装载→
//! GameSession→HUD DrawList→退出返回的结构级生命周期 × 正式世界域持有
//! 〔WorldRuntime+TickRuntime，显式时间戳驱动〕× 旧世界接缝预留面并存）。

pub mod assetflow;
pub mod assetreg;
pub mod audio;
pub mod blp;
pub mod boot;
pub mod camstate;
pub mod cmd_observer;
pub mod devchain;
pub mod dialog;
pub mod entity_store;
pub mod fdf;
pub mod font;
pub mod frame_driver;
pub mod framedef;
pub mod frametype;
#[cfg(feature = "render")]
pub mod game_hud;
pub mod game_input;
pub mod game_session;
pub mod gamemain;
pub mod glue;
#[cfg(feature = "harness")]
pub mod harness;
pub mod hudframes;
pub mod imports;
pub mod input_ring;
pub mod jass;
pub mod live_state;
pub mod loader;
pub mod loadsrc;
pub mod mapload;
/// 中立数学原语（真模／软浮点／截断换算）：render 与 world_runtime 同向下引用，
/// 不承载任何一侧的业务语义。
pub mod math;
/// 菜单流程统一实现（render 门内：game_client 菜单相位 × menu_preview 交付
/// exe 共用单一源；2026-11-18 菜单流程交付窗）。
#[cfg(feature = "render")]
pub mod menuflow;
pub mod model;
pub mod mpq;
pub mod netcmd;
pub mod netsession;
pub mod objability;
pub mod objdata;
pub mod objdb;
pub mod objinfo;
pub mod objtxt;
pub mod pe;
pub mod player_race;
pub mod prefs;
pub mod profile;
#[cfg(feature = "render")]
pub mod render;
pub mod replay;
pub mod rtti;
#[cfg(feature = "render")]
pub mod runtime_host;
pub mod save;
pub mod script_runtime;
/// 序列请求／队列原语（E-0306）：菜单角层与单位动画共用，无 UI 容器依赖。
pub mod seqreq;
pub mod session_runtime;
pub mod slk;
pub mod soundinfo;
pub mod storm;
pub mod tga;
pub mod tick_consumers;
pub mod tick_runtime;
pub mod uidref;
pub mod window;
pub mod world_entities;
pub mod world_entry;
pub mod world_events;
pub mod world_order;
pub mod world_prelude;
pub mod world_runtime;
pub mod world_state;
pub mod worldclock;
pub mod worldstart;
