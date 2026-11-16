//! glue 逐页八面纵向登记面（`glue::pageface`，P1 页面纵向班·刀1）。
//!
//! 任务口径（页面纵向实现）：每页覆盖**资源装载/FrameTree 布局/文本字体
//! 颜色贴图/焦点和命中区域/输入事件及状态转换/音频槽位/失败和返回路径**
//! 八面；只有证据闭合的分支才有行为代码，其余显式 Pending/Unsupported。
//! 本模块是该口径的**产品化登记面**：支持域 15+1 屏每页一条 [`PageFace`]
//! 记录，每面标注 [`FaceState`]（闭合面指向产品承载与证据；空洞面指向
//! 阻塞原因与证据缺口）。屏枚举/FDF 名/类名**不在本表复制**——运行期经
//! [`builders`]/[`vtables`] 单一源派生（[`PageFace::fdf`]/[`PageFace::class`]），
//! 闭合测试钉死与 [`screenmgr::SUPPORTED_SCREENS`] 的全等。
//!
//! 证据：全部消费已登记面——E-0008/E-0059③（构建/工厂链）、E-0010/E-0116/
//! E-0222/E-0216（FDF→帧树→布局→DrawList）、E-0224/E-0135（文本/贴图）、
//! E-0094④/E-0169⑤（键盘焦点）、E-0101/E-0102（fire→槽3 分发链）、
//! E-0114..E-0126/E-0144..E-0158（逐屏 case 表）、E-0029/E-0129（音频槽
//! 与过渡）、E-0165/E-0166（Loading/三屏槽55 对表）、[`super::popupface`]
//! （弹窗族调用点/响应形状=失败面的结构化承载）。
//!
//! **全页共性空洞（不猜面）**：鼠标命中/点击面——E-0101 事实⑥ 鼠标路径
//! 反证（FUN_6f149710 xref 池=键盘分发器×3+TAB 焦点×1，鼠标点击不走 hwnd
//! 解析器）+ fire 入口=控件槽4 纯虚槽（E-0102⑤ 定案）⇒ 物理鼠标事件→
//! 激活→fire 的调用位未定位（E-0101 未决⑥）+ 槽19 真体=事件结构非点测
//! （E-0094⑤ 经 evtchain 收口定案）。**每页 hit_area 恒 Pending**（[
//! HIT_AREA_HOLE]），布局矩形面已闭合（SlotQuadEval）——缺的是点→控件
//! 的原版解析链，不是几何。
//!
//! 与 docs/matrix.md §2c 的关系：§2c.1/2c.2 是 24 屏九列与全局行为面的
//! **文档视图**（页面矩阵班 2026-11-16 落地）；本模块是其中 A 类 15 屏的
//! **机器闭合视图**（页集==支持域、hit_area 恒 Pending、派生名单一源），
//! 两面互引不复制事实。§2c.3 A2「扩屏九屏槽55 字段域未对表=下一刀候选」
//! 经本班查库核实：九屏槽55 装载体字段偏移**证据不在库**（E-0166 仅
//! MM/SP/SS 三屏+E-0165 Loading；e0123/e0125/e0126 零字段对表）⇒ 该刀为
//! **取证刀**归取证窗，本表以 runtime_faces 逐屏显式登记（不猜偏移）。
//!
//! 域外注记：TeamColor 菜单（屏 21 域=B 类）不在支持域（开合链最小模型归
//! [`super::teamcolor`]；SS case0xe 触发源=E-0194①）；对局内 ESC Panel
//! 族非 24 屏（[`super::cases::escmenu`] 承载）；UNSUPPORTED_SCREENS 九屏
//! （§2c.3 C 类）由 [`screenmgr`] 闭合域声明，不在本表重复。

use super::popupface;

/// 一面的状态。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FaceState {
    /// 证据闭合且有产品面承载（surface=产品承载，evidence=证据 ID）。
    Closed {
        surface: &'static str,
        evidence: &'static str,
    },
    /// 证据空洞（blocker=阻塞原因，hole=缺口指向/未决项出处）。
    Pending {
        blocker: &'static str,
        hole: &'static str,
    },
    /// 域外/不支持面（reason=理由）。
    Unsupported { reason: &'static str },
}

/// 鼠标命中面全页共性阻塞（见模块头「全页共性空洞」）。
pub const HIT_AREA_HOLE: (&str, &str) = (
    "鼠标点击→激活→fire 入口未定位（fire=控件槽4 纯虚槽；布局矩形面已闭合）",
    "E-0101 未决⑥ fire 虚调用位枚举；E-0101 事实⑥ 鼠标路径反证；\
     E-0094⑤ 槽19 真体=事件结构非点测（evtchain 收口）",
);

/// 一页的八面登记 + 面外运行期缺口（runtime_faces）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PageFace {
    pub screen: u8,
    /// 资源装载。
    pub resource: FaceState,
    /// FrameTree/布局。
    pub layout: FaceState,
    /// 文本、字体、颜色、贴图。
    pub text_texture: FaceState,
    /// 焦点（键盘面；命中区域恒 Pending 见 [`hit_area`]）。
    pub focus: FaceState,
    /// 命中区域（鼠标）。
    pub hit_area: FaceState,
    /// 输入事件及状态转换。
    pub input_state: FaceState,
    /// 音频槽位。
    pub audio: FaceState,
    /// 失败和返回路径。
    pub fail_return: FaceState,
    /// 八面之外的本页运行期缺口（名, 状态）——显式登记不散佚。
    pub runtime_faces: &'static [(&'static str, FaceState)],
}

// ─────────────────────────
// 共性面构造（单一源；行内差异化用 FaceState 字面量）
// ─────────────────────────

const fn fdf_closed() -> FaceState {
    FaceState::Closed {
        surface: "GlueMgr::build_screen FDF 通道（builders 表名→Definitions::load 语料→帧树挂接+槽55 对表）",
        evidence: "E-0008/E-0059③/E-0010/E-0166/E-0165",
    }
}

const fn layout_closed() -> FaceState {
    FaceState::Closed {
        surface: "TreeCompiler（E-0116）+ SlotQuadEval 六求值器（E-0222）+ walk_screen DrawList（E-0216）",
        evidence: "E-0116/E-0222/E-0216",
    }
}

const fn text_closed() -> FaceState {
    FaceState::Closed {
        surface: "render::atlas（GlyphAtlas/AtlasGlyphProvider）+ text_markup_quads_e0224 + BLP mip0 解码",
        evidence: "E-0224②③/E-0217/E-0135",
    }
}

const fn focus_closed(extra: &'static str) -> FaceState {
    FaceState::Closed {
        surface: extra,
        evidence: "E-0094④/E-0169⑤（kbdnav 刀 9206771：TAB 兄弟序+槽67 传播+Enter/Space 激活）",
    }
}

const fn hit_pending() -> FaceState {
    FaceState::Pending {
        blocker: HIT_AREA_HOLE.0,
        hole: HIT_AREA_HOLE.1,
    }
}

const fn audio_closed() -> FaceState {
    FaceState::Closed {
        surface:
            "Screens::audio_for 描述符音频槽（-1=AudioAbsent 显式）+ set_screen_with_audio 过渡编排",
        evidence: "E-0029/E-0008/E-0129",
    }
}

const fn route_closed(extra: &'static str) -> FaceState {
    FaceState::Closed {
        surface: extra,
        evidence:
            "E-0008⑤⑥/E-0123/E-0125/E-0126（route_case：CaseRouted/直切/旗标/模式写/退场武装）",
    }
}

/// 扩屏九屏（5/6/7/8/9/11/13/14/15）槽55 字段域共性缺口（§2c.3 A2）。
const SLOT55_UNTABLED: (&str, FaceState) = (
    "槽55 字段域对表",
    FaceState::Pending {
        blocker: "屏槽55 装载体字段偏移证据不在库（建屏面名绑定承载，字段域留缺省）",
        hole: "§2c.3 A2 下一刀候选=取证刀（E-0166 仅 MM/SP/SS+E-0165 Loading 四屏在表）",
    },
);

/// 逐页登记表（屏序==支持域 15+1 屏；闭合测试钉死）。
pub const PAGES: [PageFace; 15] = [
    // ── 0 Title：纯代码屏（63 档零 Title 帧/57 槽仅覆写槽27 双证）──
    PageFace {
        screen: 0,
        resource: FaceState::Closed {
            surface: "纯代码屏（无 FDF 通道）；CGlueMgr 三层精灵帧=war3skins 版本化键全 MDLX",
            evidence: "E-0102⑦/E-0059/E-0233①②",
        },
        layout: FaceState::Closed {
            surface: "spritelayers::build_layers 三层（Background/TopLeft/TopRight）+模型正交投影带",
            evidence: "E-0233③/E-0235（FUN_6f0d30f0=正交投影矩阵）",
        },
        text_texture: FaceState::Closed {
            surface: "MainMenu3d 背景（MODEL3D-BG 骨架动画面+TEXS 纹理 mip0）",
            evidence: "E-0233①/E-0235 刀10·⑤（menu_preview MODEL3D-SKEL 接线）",
        },
        focus: focus_closed("kbdnav 四导航键面承载 Title case1（工程承载声明）"),
        hit_area: hit_pending(),
        input_state: FaceState::Closed {
            surface: "evtrt::dispatch_title：case1→SetScreen(2)",
            evidence: "E-0126⑩/E-0063（Title 槽3 单事件 1）",
        },
        audio: audio_closed(),
        fail_return: FaceState::Unsupported {
            reason: "启动首屏无返回/失败路径（E-0126⑩ 仅事件1→SetScreen(2)）",
        },
        runtime_faces: &[(
            "Title 事件1 物理触发源",
            FaceState::Pending {
                blocker: "触发源宿主侧未逐键取证",
                hole: "E-0126 未决⑤（kbdnav 四键面=工程承载非原版映射）",
            },
        )],
    },
    // ── 1 Loading ──
    PageFace {
        screen: 1,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: FaceState::Closed {
            surface: "零注册/零 case（E-0102 屏表 [1]）——无键盘交互面",
            evidence: "E-0102/E-0008",
        },
        hit_area: hit_pending(),
        input_state: FaceState::Closed {
            surface: "零 case 屏（E-0102 屏表 [1]）；装载态门 this+0x168 由装载流自管",
            evidence: "E-0102/E-0064（槽14/20/21/27 装载态门族）",
        },
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "槽21 特例 0x201（E-0064③）+装载失败弹窗请求登记（popupface 屏1 行 0x80）",
            evidence: "E-0064/E-0165 §B2",
        },
        runtime_faces: &[
            (
                "LoadingBar 进度值",
                FaceState::Pending {
                    blocker: "进度值生产方=运行期（进程内装载链）",
                    hole: "E-0193 未决①（进度链内层=全局表按槽查询器）；E-0206 环境阻塞",
                },
            ),
            (
                "对局装载流→屏1 进入接线",
                FaceState::Closed {
                    surface: "启动体成功支桥=既有 set_screen_with_audio(1)（E-0212 成功支「双校验→SetScreen→世界启动」装配序）；MM delayed==1 跳过=载入流自管（E-0121②）；失败支不切屏（289 失败锚）——tests/loading_vertical_e0212_e0121 纵向承载",
                    evidence: "E-0212 事实A/E-0121②/E-0177",
                },
            ),
        ],
    },
    // ── 2 MainMenuFrame ──
    PageFace {
        screen: 2,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）+槽67 焦点传播"),
        hit_area: hit_pending(),
        input_state: FaceState::Closed {
            surface: "evtrt::dispatch_main_menu 34 case：切屏族/延迟写/退场形状执行，余 Recorded",
            evidence: "E-0114/E-0121",
        },
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "退出链 case0xc/0xd+slot21 四路+ESC=slot21；弹窗请求登记（popupface 屏2 六行）",
            evidence: "E-0114/E-0121③/E-0121 A 节",
        },
        runtime_faces: &[
            (
                "版本戳 CTextFrame 显示",
                FaceState::Pending {
                    blocker: "CTextFrame vtable VA 未在档不建 arena 帧（装载显示链模型在 builders）",
                    hole: "E-0166④（显示门 DAT_6fbe55a8；builders.rs 版本戳段口径）",
                },
            ),
            (
                "BattleNet/Realm 按钮使能门",
                FaceState::Pending {
                    blocker: "使能态写方=运行期（FUN_6f029ab0()==0 门）",
                    hole: "E-0166①/E-0190（记录域 2∧0x13 语言门+BN 禁用）",
                },
            ),
        ],
    },
    // ── 3 OptionsMenu ──
    PageFace {
        screen: 3,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav+opttabs（点任一 tab 先 slot67(1)@+0x29c=OKButton 显示）"),
        hit_area: hit_pending(),
        input_state: FaceState::Closed {
            surface: "evtrt::dispatch_options 24 case：三 tab/OK/Cancel/设备族执行；ESC=Cancel 同体",
            evidence: "E-0120/E-0121/E-0167①②",
        },
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "OK=写偏好+应用分发+延迟 2；Cancel=回滚集条件重读；弹窗请求登记（popupface 屏3 行 0x200）",
            evidence: "E-0120②/E-0121②④/E-0064 槽11",
        },
        runtime_faces: &[(
            "偏好注册表落盘（全量保存 FUN_6f029280）",
            FaceState::Pending {
                blocker: "写链形状在档，实际 IO 产品实现沿留",
                hole: "E-0005/E-0184（写侧哨兵 0x4f/0x50）；E-0204 注记（产品实现沿留）",
            },
        )],
    },
    // ── 4 SinglePlayerMenu ──
    PageFace {
        screen: 4,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: FaceState::Closed {
            surface: "evtrt::dispatch_single_player：五模式选择（request_mode_select→case0x1a 消费）",
            evidence: "E-0122②⑤",
        },
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "case0x1a 字段驱动退场（旗|=1+SetScreen([esi+0x2c0])）+Cancel id2；弹窗请求登记（popupface 屏4 两行）",
            evidence: "E-0122⑤/E-0063/E-0122",
        },
        runtime_faces: &[(
            "战役进度判定分流（槽30 入场）",
            FaceState::Pending {
                blocker: "FUN_6f214220/6f20d830 体未逐",
                hole: "E-0122 沿留（E-0064 槽30 锚）",
            },
        )],
    },
    // ── 5 Skirmish ──
    PageFace {
        screen: 5,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 15 case（Play=0x0b/AdvOpt/MapInfo/Cancel）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "Cancel case0x0c（CaseRouted）；Play 失败面弹窗请求登记（popupface 屏5 行 0x200）",
            evidence: "E-0123 事实⑤/E-0229 事实⑤",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "地图列表内容填充",
                FaceState::Pending {
                    blocker: "列表条目生产链未取（查库零命中）",
                    hole: "本班登记空洞——归取证窗（候选=CCampaignListBox 族邻域 E-0160）",
                },
            ),
            (
                "Play→对局装载 handoff",
                FaceState::Pending {
                    blocker: "启动体静态链在档但地图选择内容阻塞实参",
                    hole: "E-0229 刀F3（Play 链十站）+mapload::loadchain；game_session::LoadSession 在档",
                },
            ),
        ],
    },
    // ── 6 CustomCampaignMenu ──
    PageFace {
        screen: 6,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 10 case（OK 列表装载/Cancel 切屏 4）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "Cancel case1→切屏 4；Campaign case0xf 孪生弹窗（popupface SHAPE_ONLY 行）",
            evidence: "E-0123 事实⑤/E-0123 事实③",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "自定义战役列表装载执行",
            FaceState::Pending {
                blocker: "mode1 0x1cc 记录带/列表条目执行未接",
                hole: "E-0160（容器与源档收尾）；执行接线沿留",
            },
        )],
    },
    // ── 7 CampaignMenu ──
    PageFace {
        screen: 7,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 11 case（难度分支 {1,3,4}/教程标记/场景装载）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "BackButton case0+case0x10/0x14 全清退场（DAT_6fb69028=7）；孪生弹窗 SHAPE_ONLY 登记",
            evidence: "E-0123 事实②⑤",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "战役场景装载执行（FUN_6f2ce650 四支）",
            FaceState::Pending {
                blocker: "逐段语义在档，执行接线未铺",
                hole: "E-0191（入口门 this+0x3d8 四支定案）",
            },
        )],
    },
    // ── 8 LMJoin（LocalMultiplayerJoin）──
    PageFace {
        screen: 8,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 14 case（E-0125 两屏刀）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "case0xd 退场路（旗|=1+SetScreen 同形 LS case0xa）；路由族闭合",
            evidence: "E-0125/E-0158",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "LAN 会话执行",
            FaceState::Unsupported {
                reason: "P3 联网表面边界（2026-11-14 用户令：联网面经平台，客户端静态面后置）",
            },
        )],
    },
    // ── 9 LMCreate（LocalMultiplayerCreate）──
    PageFace {
        screen: 9,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 15 case（Play 2178B 主路/AdvOpt/MapInfo/Cancel）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "Cancel case1→切屏 8；case4 弹窗 SHAPE_ONLY 登记",
            evidence: "E-0123 事实⑤",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "创建游戏主路执行（FUN_6f2cd000）",
            FaceState::Unsupported {
                reason: "P3 联网表面边界（同 LMJoin）",
            },
        )],
    },
    // ── 11 GameChatroom ──
    PageFace {
        screen: 11,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 19 case（E-0125/E-0158 聊天色码串实消费在档）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "退场 case 族（E-0158 表）；路由闭合",
            evidence: "E-0125/E-0158",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "聊天室会话执行",
            FaceState::Unsupported {
                reason: "P3 联网表面边界（同 LMJoin）",
            },
        )],
    },
    // ── 12 ScoreScreen ──
    PageFace {
        screen: 12,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav+槽55 尾组焦点音频 FUN_6f09cca0(1,0,0)"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 15 case（tab 0..4/排序 5..9/方向/退场 0xd 哨兵）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "case0xd 退场族（guard !=0x11→哨兵写+旗清位）；TeamColor case0xe 关闭链执行面 route_ss_team_color（GlueMgr 域面板+空谓词门早退）",
            evidence: "E-0126①②/E-0194①②",
        },
        runtime_faces: &[(
            "结算数据 12/5/4 运行期填充",
            FaceState::Pending {
                blocker: "资源对拍余量=运行期填充面",
                hole: "E-0194③/E-0166③",
            },
        )],
    },
    // ── 13 ViewReplay ──
    PageFace {
        screen: 13,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav+焦点音频 tag7（case9）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 10 case（OK/Cancel/信息路/退场 mode=4）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "Cancel case1 直切 4（direct_switch）；OK 失败弹窗请求登记（popupface 屏13 行 0x200）+回退",
            evidence: "E-0126③⑤",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "回放装载执行（case0→FUN_6f2d8a60）",
            FaceState::Pending {
                blocker: "读侧容器在档（replay.rs），对局会话接线归 P2 纵向",
                hole: "E-0126⑤/E-0214（replay.rs 读侧刀2）",
            },
        )],
    },
    // ── 14 LoadSaved ──
    PageFace {
        screen: 14,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav+焦点音频 tag6（case8）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 10 case（OK 装载/Cancel/存档准备路/退场）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "Cancel case1 直切 4（音频会话停+切屏族 4）；孪生弹窗响应（popupface RESPONSE_SITES VR4≡LS3/VR5≡LS4）",
            evidence: "E-0126⑥⑦",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "存档装载执行（case0→CSaveGame 会话族）",
            FaceState::Pending {
                blocker: "读侧链在档（save.rs），对局会话接线归 P2 纵向",
                hole: "E-0126⑥/E-0076/E-0119（save.rs 读侧）",
            },
        )],
    },
    // ── 15 BattleNetMainFrame ──
    PageFace {
        screen: 15,
        resource: fdf_closed(),
        layout: layout_closed(),
        text_texture: text_closed(),
        focus: focus_closed("kbdnav TAB 兄弟序（注册序投影）"),
        hit_area: hit_pending(),
        input_state: route_closed("route_case 26 case（BNET_MAIN_CASES；六面闭合扩入 2026-11-14）"),
        audio: audio_closed(),
        fail_return: FaceState::Closed {
            surface: "case0x19 handler=SetScreen 本体（ExitSwitchArmed esi+0x168）；〔弹窗〕族 SHAPE_ONLY 登记",
            evidence: "E-0118/E-0063 CALLERS 行",
        },
        runtime_faces: &[
            SLOT55_UNTABLED,
            (
                "网络态/账号面板执行",
            FaceState::Unsupported {
                reason: "P3 联网表面边界（E-0199/E-0200 深语义=P3 消费窗）",
            },
        )],
    },
];

/// 按屏枚举查页登记。
pub fn page(screen: u8) -> Option<&'static PageFace> {
    PAGES.iter().find(|p| p.screen == screen)
}

impl PageFace {
    /// FDF 名（单一源派生自 builders 表；Title=纯代码屏名）。
    pub fn fdf(&self) -> &'static str {
        super::builders::builder(self.screen as usize)
            .map(|b| b.frame_def)
            .unwrap_or("")
    }

    /// RTTI 类名（单一源派生自 vtables 主表）。
    pub fn class(&self) -> &'static str {
        super::vtables::screen_vtable(self.screen as usize)
            .map(|v| v.class)
            .unwrap_or("")
    }

    /// 本页弹窗请求行（popupface 派生，不在本表复制）。
    pub fn popup_requests(&self) -> impl Iterator<Item = &'static popupface::PopupCallSite> {
        popupface::requests_for_screen(self.screen)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 闭合：页集==支持域 15+1 屏全等（与 screenmgr 支持门同一域）。
    #[test]
    fn pages_match_supported_domain() {
        let mut want: Vec<u8> = crate::glue::screenmgr::SUPPORTED_SCREENS.to_vec();
        want.sort_unstable();
        let mut got: Vec<u8> = PAGES.iter().map(|p| p.screen).collect();
        got.sort_unstable();
        assert_eq!(got, want, "pageface 页集与 SUPPORTED_SCREENS 全等");
    }

    /// 全页 hit_area 恒 Pending（鼠标命中面全页共性空洞——无页冒充闭合）。
    #[test]
    fn hit_area_pending_everywhere() {
        for p in PAGES.iter() {
            assert!(
                matches!(p.hit_area, FaceState::Pending { .. }),
                "屏 {} hit_area 必须 Pending（E-0101 未决⑥）",
                p.screen
            );
        }
    }

    /// 派生面单一源：fdf/class 与 builders/vtables 表一致。
    #[test]
    fn derived_names_single_source() {
        for p in PAGES.iter() {
            assert!(!p.fdf().is_empty(), "屏 {} fdf 名非空", p.screen);
            assert!(!p.class().is_empty(), "屏 {} 类名非空", p.screen);
        }
        assert_eq!(PAGES[0].fdf(), "Title");
        assert_eq!(PAGES[2].fdf(), "MainMenuFrame");
    }

    /// FDF 通道屏资源面恒闭合；Title 恒纯代码屏（两形态不混）。
    #[test]
    fn resource_face_shapes() {
        for p in PAGES.iter() {
            let closed = matches!(p.resource, FaceState::Closed { .. });
            assert!(closed, "屏 {} 资源面必须 Closed 或显式另型", p.screen);
        }
        // Title 纯代码屏：资源面 surface 不指向 FDF 通道。
        let surface = match PAGES[0].resource {
            FaceState::Closed { surface, .. } => surface,
            _ => panic!("Title 资源面闭合"),
        };
        assert!(surface.contains("纯代码屏"), "Title 资源面=纯代码屏口径");
    }
}
