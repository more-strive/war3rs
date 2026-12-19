//! CGlueMgr 静态屏幕表：屏幕描述符表 + GlueScreen 音频槽表（Game.dll 静态数据）。
//!
//! 证据：E-0008（描述符表 `0x6fb69040` = 24 项 ×12B `{标题串VA, 构建函数VA, 音频索引}`；
//! 音频槽表 `0x6f97b980` = 17 对 `{音乐名, 背景循环帧名}`，经描述符 +8 索引；音频 -1 的
//! 17..23 为对话框/子屏；名字按 `"%s_V%d"` 拼 `DAT_6fb592f0` 后查表）、
//! E-0020（24 屏构造包装与类归属）、E-0029（本实现 + 真档回归）。
//!
//! 只做**静态表读取**：屏枚举 → 标题/构建函数/音频槽，以及版本化命名格式化。
//! 未取证面不实现：`SetScreen`（FUN_6f2e6520）状态机与屏幕切换副作用、构建函数被调语义、
//! 音乐/循环帧的查找与播放（FUN_6f324ad0/6f33b540/6f2afb60）、屏幕对象构造——均在 E-0008
//! 未决项内，此处不臆造行为。
//!
//! 五子面（E-0090 产品化，静态常量表 + 活档互证）：
//! [`builders`]（E-0013 构建器薄壳全表）、[`vtables`]（E-0064 主/次表 RTTI）、
//! [`overrides`]（E-0064 逐屏覆写 + 槽55 按钮锚）、[`setscreen`]（E-0063 调用点/约定）、
//! [`gluemgr`]（E-0059 CGlueMgr 57 槽）；第六面 [`controls`]（E-0108 控件族八类契约）。
//! 第七面 [`events`]（E-0102 屏事件号全表：注册对/case 集/类别键族）。
//! 第八面 [`netglue`]（E-0109 网上对战房间屏：RTTI 类族/事件码/SLOT/消息族）。
//! 第九面 [`bnet`]（E-0118 Battle.net 屏族：33 类双表/101 case/入场门）。
//! 第九面 [`cases`]（E-0144 屏级 case 语义：MainMenu/OptionsMenu
//! 两屏 case→handler→定性全表+延迟切屏闭环+偏好写/回滚集）。
//! 第十面 [`evtchain`]（E-0101 控件事件号起源链：注册对三步链→观察者绑定→
//! fire 守卫→屏槽3 派发 + 槽7 激活/槽66 可见性传播机制模型）。
//! 第十一面 [`hostface`]（E-0094 余面：消息宿主面机制——槽3 基线转发/
//! 广播三族 31-33/上冒对 34-35/槽9 面/槽19 命中 walker/构建器装载路径/
//! 槽14 覆写三例）。
//! 2026-11-12 消费窗线三追加：[`cases`] 第十二面（E-0192/E-0167 消费——
//! 对局内 ESC 三 Panel 45 case+MainPanel +0x168 状态机 FDF 实名域+
//! OptionsPanel 四 tab 状态名域）、[`bnet`] ChatPanel 67 路深语义名表
//! （E-0118 case 语义摘要消费）、[`netglue`] 第十三面（E-0109 事实⑥×
//! keybodies 两屏 case→分发体逐语义+E-0200 全谱名表）、[`builders`]
//! 追加段（E-0188/E-0168——CTextFrame 42 站→38 宿主逐屏落名）。
//! 运行期面 [`screenmgr`]（P1 线一刀③：CGlueMgr 运行期屏幕管理器——
//! 工厂链/SetScreen 状态机/延迟切屏闭环/首批四屏构建器）。
//! 控件运行体 [`ctrlrt`]（P1 线一刀④：八类控件契约→可交互控件——
//! 域A/域B 通知位/按下释放焦点悬停/槽60/61/66/67 通知与传播/槽3 点击）。
//! 事件链运行期 [`evtrt`]（P1 线一刀⑤：注册→fire→观察者→屏槽3→动作——
//! 切屏/偏好应用全链 headless 模型）。
//! 对局内 UI 宿主 [`gameui`]（E-0165/E-0167/E-0177/E-0213 收拢刀：CGameUI 单例与
//! ctor 身份/宿主域表/四件惰性域族/模态菜单栈机制/39 项名→工厂注册表/对局判据——
//! 宿主对象面，镜头与暂停命令契约仍归 [`crate::camstate`]）。
//! 游戏结束 [`gameover`]（E-0177/E-0196 消费：CGameOverMenu 11 槽/三 case 去向/
//! 离场链与结算屏分叉/GRD 四绑定/文案变体/帧显隐极性）。
//! 队伍颜色 [`teamcolor`]（E-0163②③④/E-0195①②③/E-0194①② 消费：95 槽接口
//! 六分组/皮肤登记表/键盘门谓词/结算屏↔面板开合链）。
//! 静态名串池 [`strpool`]（E-0008 未决⑤⑥ 收口刀：`0x6f97c168..0x6f97c3ea` 35 条
//! 串池全表与边界——「截断字符串区」实为导出面产物，非二进制事实；相邻
//! `0x6f950d98..0x6f950da8` 五枚浮点常量全映像零引用=死常量组负证）。
//! 生命周期时序 [`ingame`]（P2 纵向一刀·窗 1：装载 → CGameUI 构造 → 对局态 →
//! 离场回 glue 的相位机；`0x11` 不判失败、采样跳步必记、`Live` 仅他机可置入）。
//! 页面纵向登记 [`pageface`]（P1 页面纵向班·刀1：支持域 15 屏逐页八面
//! 机器闭合视图——docs/matrix.md §2c 的代码面承载；鼠标命中面全页共性
//! Pending=E-0101 未决⑥；刀3 补纵向三面 [`pageface::FLOW_FACES`] 按钮/
//! 状态机/返回路径=任务 11 面口径）、弹窗族 [`popupface`]（E-0246 消费
//! 改写：FUN_6f090b00=按名取串原语〔缓冲容量族〕+DialogWar3 真弹窗链+
//! 取串站点表 [`popupface::FETCH_SITES`] 三元组钉值+回投 kind 判别器
//! [`popupface::response_dispatch`]；弹窗 UI 运行面=已落 `dialog::face`
//! +GlueMgr 宿主方法，沿留未决=[`popupface::DISPLAY_UI_RESIDUALS`]）
//! 与页面状态机 [`pageflow`]（刀3：从
//! `mgr.log` 重放逐屏相位轨迹，表外转换=违规；未证分支集中
//! [`pageflow::UNSUPPORTED_BRANCHES`]；弹窗 UI 生命周期台账
//! [`pageflow::DialogUiRecord`]）。

pub mod bnet;
// E-0273 事实④消费刀（2026-12-19 MENU-CSCREENS-W）：BN init/case0x1b 状态机行为序（与 bnet.rs 静态表分域）。
pub mod bnet_state;
pub mod bngate;
// E-0273 事实①消费刀（2026-12-19 MENU-CSCREENS-W）：Credits 装载行为序形状（装载执行面归 E-0338 裁定不接线）。
pub mod builders;
pub mod credits_launch;
// E-0316 增补 S9ROWS-EV 消费刀（2026-12-07 S9ROWS-W）：地图显示名提取半边（FUN_6f76dfc0 体）＋路径缓存。
pub mod displayname;
// E-0322 消费刀（2026-12-02 M21）：Campaign 屏 7 战役表/64 位解锁位/难度回写与 3D 背景路径解析。
pub mod campaign;
// E-0329 消费刀（2026-12-03 M22）：Campaigns.w3p 纯文本 INI 读写与 64 位有符号十进制 %I64d 往返。
pub mod campaign_profile;
pub mod cases;
pub mod controls;
pub mod ctrlrt;
pub mod events;
pub mod evtchain;
pub mod evtctx;
pub mod evtrt;
pub mod gameover;
pub mod gameui;
pub mod getstr;
pub mod gluemgr;
pub mod hostface;
pub mod ingame;
pub mod lansession;
// E-0316/E-0317 消费刀（2026-12-02 M16/M18）：Skirmish 地图列表浏览器＋行渲染/MapInfoPane
pub mod mapinfo;
pub mod maplist;
// E-0329 消费刀（2026-12-03 M22）：war3map.mmp 二进制解析与 16×16 BGRA 光栅叠加。
pub mod mmp;
// U-NAV-4 消费建模：CLoading 装载帧泵执行面（E-0271③④+E-0238⑦）。
pub mod loadingpump;
// E-0338 消费刀（2026-12-10 LOADCHAIN-W）：会话命令通道 64 桶键注册表
// （FUN_6f30c180/6f3119c0/6f311ae0 体级）。
pub mod session_channel;
// E-0277 消费刀：列表滚动泵链（首行计算/选择域状态机/行命中/事件 6·8）。
pub mod listscroll;
pub mod mousehit;
pub mod netglue;
pub mod overrides;
pub mod pageface;
pub mod pageflow;
// E-0122 增补（SP4ROWS-EV）消费刀（2026-12-10 SP4ROWS-W）：档案集合单例族——
// 扫描装载/按名查选/盘面新建落盘（屏 4 档案板数据域）。
pub mod popupface;
pub mod profile_store;
// E-0277 消费刀：QuickReplay/Confirm 模态创建族+观看最近回放触发链+
// 0x11 哨兵命名空间消解。
pub mod qrmodal;
pub mod screenmgr;
// E-0322 消费刀（2026-12-02 M21）：CListBoxWar3 反向滚动条、滚轮步进、首可见行与对齐/复位。
pub mod scroll;
pub mod setscreen;
// E-0306 增补节/增补二消费刀（2026-12-01 M9/M12）：胶合层序列请求／队列原语已迁顶层
// （`crate::seqreq`，2026-12-07 架构刀 R2），此处不再声明。
// E-0329 消费刀（2026-12-03 M22）：CPlayerSlot 5 组控件使能权限矩阵 FUN_6f282960。
pub mod slot_perm;
// E-0329 消费刀（2026-12-03 M22）：ViewReplay(.w3g) / LoadSaved(.w3z) 元数据直读解析。
pub mod sp_meta;
pub mod spritelayers;
pub mod strpool;
// E-0277 消费刀：TeamSetup/PlayerSlot 屏族 handler 体语义（11+6 case、
// setter 族、9B 行带、装载序、在线/本地双路门）。
pub mod teamcolor;
pub mod teamsetup;
// E-0325 增补三消费刀（2026-12-09 MENU-CHAT-HIST-W）：`CTextArea` 多行文本区——ctor 终态／
// apply[24] 位表／MaxLines／追加与清空／行解析 ring／几何纯核／字体口径（屏 11 聊天历史宿主）。
pub mod textarea;
pub mod vtables;
// E-0322 消费刀（2026-12-02 M21）：CustomCampaign `.w3f` 二进制解析器与 CampaignInfoPane 映射。
pub mod w3f;
// E-0325 增补一消费刀（2026-12-03）：W3GS（0xF7）局域网 UDP 6112 发现与 TCP 握手/大厅同步协议单源。
pub mod w3gs;
// E-0315 消费刀（2026-12-02 M15）：通用表单控件状态机与原版计算原语
// （CCheckBox / CSlider / CPopupMenu+CMenu / CEditBox / COptionsConfirmDialog）。
pub mod widgets;

use crate::pe::PeImage;

/// 屏幕描述符表 VA（E-0008：24 项 × 12B）。
pub const DESCRIPTOR_TABLE_VA: u32 = 0x6fb6_9040;
/// 描述符项数（枚举 0..23，E-0008）。
pub const DESCRIPTOR_COUNT: usize = 24;
/// 描述符项字节数（`{u32 标题串VA, u32 构建函数VA, i32 音频索引}`）。
pub const DESCRIPTOR_SIZE: usize = 12;
/// GlueScreen 音频槽表 VA（17 对 × 8B，E-0008）。
pub const AUDIO_TABLE_VA: u32 = 0x6f97_b980;
/// 音频槽数（对应主屏枚举 0..0x10，E-0008）。
pub const AUDIO_SLOT_COUNT: usize = 17;
/// 无音频槽标记（对话框/子屏 17..23，E-0008）。
pub const NO_AUDIO: i32 = -1;

/// 单串读取上限（防越界；屏名/音乐名均远短于此）。
const CSTR_MAX: usize = 64;

/// 一屏的静态描述（枚举 → 标题 / 构建函数 / 音频槽）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenDescriptor<'a> {
    /// 屏幕枚举（表内物理序号，0..23）。
    pub index: usize,
    /// 标题串（= FrameDef 名，E-0008）。
    pub title: &'a str,
    /// 构建函数 VA（E-0020 构造包装族）。
    pub builder_va: u32,
    /// 音频槽索引；`NO_AUDIO`(-1) 表示无音频（对话框/子屏）。
    pub audio_slot: i32,
}

/// 一组音频槽（音乐名 + 背景循环帧名）。
///
/// `None` = 原版表内指针为 NULL（如槽 0 的音乐），`Some("")` = 指向空串常量
/// （`0x6f950d90`）。两者在数据层不同，但**语义差异未经代码级证实**（E-0008 未决），
/// 故如实区分保留，不合并成"无音乐"。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AudioSlot<'a> {
    pub music: Option<&'a str>,
    pub loop_frame: Option<&'a str>,
}

impl<'a> AudioSlot<'a> {
    pub fn new(music: Option<&'a str>, loop_frame: Option<&'a str>) -> Self {
        Self { music, loop_frame }
    }
}

/// 解析失败原因。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GlueError {
    /// 描述符表不在文件映射内。
    DescriptorTableOutOfRange,
    /// 第 i 项读不出。
    DescriptorOutOfRange(usize),
    /// 第 i 项标题串读不出。
    TitleBroken(usize),
    /// 音频槽表读不出。
    AudioTableOutOfRange,
    /// 第 slot 槽的第 field 个指针（0=音乐 1=循环帧）指向不可读串。
    AudioStringBroken(usize, usize),
}

/// 24 屏静态表（描述符 + 音频槽）。
#[derive(Debug)]
pub struct Screens<'a> {
    descriptors: Vec<ScreenDescriptor<'a>>,
    audio: Vec<AudioSlot<'a>>,
}

impl<'a> Screens<'a> {
    /// 从 Game.dll 映像解析两张静态表。
    pub fn parse(image: &PeImage<'a>) -> Result<Self, GlueError> {
        let table_rva = image
            .va_to_rva(DESCRIPTOR_TABLE_VA)
            .ok_or(GlueError::DescriptorTableOutOfRange)?;
        if image.rva_to_offset(table_rva).is_none() {
            return Err(GlueError::DescriptorTableOutOfRange);
        }

        let mut descriptors = Vec::with_capacity(DESCRIPTOR_COUNT);
        for i in 0..DESCRIPTOR_COUNT {
            let base = table_rva + (i * DESCRIPTOR_SIZE) as u32;
            let title_va = image
                .read_u32(base)
                .ok_or(GlueError::DescriptorOutOfRange(i))?;
            let builder_va = image
                .read_u32(base + 4)
                .ok_or(GlueError::DescriptorOutOfRange(i))?;
            let audio_slot = image
                .read_i32(base + 8)
                .ok_or(GlueError::DescriptorOutOfRange(i))?;
            let title_rva = image.va_to_rva(title_va).ok_or(GlueError::TitleBroken(i))?;
            let title = image
                .cstr(title_rva, CSTR_MAX)
                .ok_or(GlueError::TitleBroken(i))?;
            descriptors.push(ScreenDescriptor {
                index: i,
                title,
                builder_va,
                audio_slot,
            });
        }

        let audio_rva = image
            .va_to_rva(AUDIO_TABLE_VA)
            .ok_or(GlueError::AudioTableOutOfRange)?;
        let mut audio = Vec::with_capacity(AUDIO_SLOT_COUNT);
        for slot in 0..AUDIO_SLOT_COUNT {
            let base = audio_rva + (slot * 8) as u32;
            let music = image
                .read_u32(base)
                .ok_or(GlueError::AudioTableOutOfRange)?;
            let frame = image
                .read_u32(base + 4)
                .ok_or(GlueError::AudioTableOutOfRange)?;
            audio.push(AudioSlot {
                music: read_optional_str(image, music, slot, 0)?,
                loop_frame: read_optional_str(image, frame, slot, 1)?,
            });
        }

        Ok(Self { descriptors, audio })
    }

    /// 24 项描述符（枚举顺序）。
    pub fn descriptors(&self) -> &[ScreenDescriptor<'a>] {
        &self.descriptors
    }

    /// 17 个音频槽。
    pub fn audio_slots(&self) -> &[AudioSlot<'a>] {
        &self.audio
    }

    /// 按枚举取描述符。
    pub fn descriptor(&self, index: usize) -> Option<&ScreenDescriptor<'a>> {
        self.descriptors.get(index)
    }

    /// 按标题（FrameDef 名）取描述符——原版按名查屏幕的静态侧对应（E-0008）。
    pub fn descriptor_by_title(&self, title: &str) -> Option<&ScreenDescriptor<'a>> {
        self.descriptors.iter().find(|d| d.title == title)
    }

    /// 主屏数（有音频槽的枚举数 = 0..0x10 共 17 个，E-0008）。
    pub fn main_screen_count(&self) -> usize {
        self.descriptors
            .iter()
            .filter(|d| d.audio_slot != NO_AUDIO)
            .count()
    }

    /// 屏枚举 → 音频槽（`NO_AUDIO`、越界、槽位越界均返回 `None`）。
    pub fn audio_for(&self, index: usize) -> Option<&AudioSlot<'a>> {
        let slot = self.descriptor(index)?.audio_slot;
        if slot < 0 {
            return None;
        }
        self.audio.get(slot as usize)
    }
}

/// `"%s_V%d"` 版本化命名（E-0008 音频名拼装 / E-0020 `CampaignFile_V%d` 同源格式）。
///
/// `version` 即 `DAT_6fb592f0` 原值，原样透传；ROC/TFT 到具体数值的映射未单独取证，
/// 故不在此处替调用方解释。
pub fn versioned_name(base: &str, version: u32) -> String {
    format!("{base}_V{version}")
}

fn read_optional_str<'a>(
    image: &PeImage<'a>,
    va: u32,
    slot: usize,
    field: usize,
) -> Result<Option<&'a str>, GlueError> {
    if va == 0 {
        return Ok(None);
    }
    let rva = image
        .va_to_rva(va)
        .ok_or(GlueError::AudioStringBroken(slot, field))?;
    image
        .cstr(rva, CSTR_MAX)
        .map(Some)
        .ok_or(GlueError::AudioStringBroken(slot, field))
}
