//! HUD 控制台真图（美术链）：把宿主抽出的 `HumanUITile04` 拼成命令栏
//! 条带垫在 [`HudBar`] 的 zone 层之下，`human-transport-slot` 金边框
//! 铺进技能/物品格与头像框当槽底。
//!
//! # 选材实证（war3.mpq 语料，像素级扫描）
//!
//! HumanUITile01/02 底带大面是**透明腔**（BLP 调色板 0 号 = alpha0——
//! 控制台本是带镂空的覆盖件，全宽干净墙皮不存在）；Tile04（64×512）
//! 是拉伸段，设计本职就是横向重复。取两段拼条带：
//!
//! - 石檐带 y200-320（y224-256 为 100% 实心段；256-320 带凹槽板，
//!   镂空处透出父节点底色——正是原版「嵌板」观感）
//! - 火光底缘 y424-512（alpha 渐变，叠在石带下沿成熔炉光）
//!
//! 24 次平铺成 1536×120 源宽（常规窗宽水平拉伸 ≤1.25×，与原版宽屏
//! 同量级）。格子框取 `UI\Widgets\Console\Human\human-transport-slot`
//! （64×64）——1.26 的 fdf 集里**没有**命令按钮框（FrameDef.toc 全
//! 集实证：CommandButton 模板为引擎内置无独立贴图），该运输装载格件
//! 是档内唯一真实格子框（Widgets\Console 全目录 107 张仅此一件）：
//! 金边环 + 软角渐变 + alpha224 黑垫——黑垫即原版槽底，图标叠上只
//! 露边环。分层照 [`crate::loading::LoadingScreen`] 先例：宿主
//! （w3cli art 层）抽图解码，本模块做像素加工与挂载——w3render 不碰
//! w3mpq。缺席（未传 `--art`/档缺失/尺寸异形）全链降级回半透明色块
//! （框缺席 = 程序色块边框），美术是增益不是门槛。

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::hud::{
    FoodText, GoldText, HudBar, HudSlot, LumberText, PortraitBox, ResourceIcon, BAR_HEIGHT,
};
use super::minimap::{self, MinimapPanel};
use super::tex::image_from_texture;
mod native;
pub use native::ConsolePiece;

/// Tile04 原生尺寸（[`ConsoleSkin::new`] 据此拦异形）
const TILE_W: u32 = 64;
const TILE_H: u32 = 512;
/// 石檐带源行区间（条带高 = 320-200）
const STONE_Y0: u32 = 200;
const STONE_Y1: u32 = 320;
/// 火光底缘源行区间（叠在条带下沿 88 行）
const GLOW_Y0: u32 = 424;
const GLOW_Y1: u32 = 512;
/// 平铺次数（64×24 = 1536 源宽）
const REPS: u32 = 24;
/// 格子框原生尺寸（transport-slot；[`ConsoleSkin::with_slot_frame`] 据此拦异形）
const FRAME_W: u32 = 64;
const FRAME_H: u32 = 64;

/// 控制台皮：宿主从游戏 MPQ 抽出的原生 Tile04（+ 可选格子框/小地图框）。
/// 挂载时在客户端 [`Self::strip`] 裁剪平铺成条带——抽取在宿主，像素
/// 加工在这层。
pub struct ConsoleSkin {
    header_button: Option<w3formats::blp::Texture>,
    resource_icons: [Option<w3formats::blp::Texture>; 3],
    native: Vec<ConsolePiece>,
    tile: w3formats::blp::Texture,
    /// 技能/物品格与头像框的金边框（human-transport-slot）。可选增强件：
    /// 缺席时格子保持程序色块边框（与背板独立降级）
    slot_frame: Option<w3formats::blp::Texture>,
    /// 小地图石垛框（HumanUITile01）。可选增强件：缺席时小地图保持
    /// 程序色块边框（与背板/格子框独立降级）
    minimap_frame: Option<w3formats::blp::Texture>,
    pub(crate) header_layout: Option<w3formats::fdf::layout::HeaderBarLayout>,
    pub(crate) resource_layout: Option<w3formats::fdf::layout::ResourceBarLayout>,
}

impl ConsoleSkin {
    pub fn with_header_button(mut self, texture: w3formats::blp::Texture) -> Self {
        self.header_button = Some(texture);
        self
    }
    /// 尺寸闸：只收原生 64×512（异形 = None，全链降级回色块）
    pub fn new(tile: w3formats::blp::Texture) -> Option<Self> {
        (tile.width == TILE_W && tile.height == TILE_H).then_some(Self {
            header_button: None,
            resource_icons: [None, None, None],
            native: Vec::new(),
            tile,
            slot_frame: None,
            minimap_frame: None,
            header_layout: None,
            resource_layout: None,
        })
    }

    pub fn with_header_layout(mut self, layout: w3formats::fdf::layout::HeaderBarLayout) -> Self {
        self.header_layout = Some(layout);
        self
    }

    pub fn with_resource_layout(
        mut self,
        layout: w3formats::fdf::layout::ResourceBarLayout,
    ) -> Self {
        self.resource_layout = Some(layout);
        self
    }

    pub fn with_resource_icons(mut self, icons: [Option<w3formats::blp::Texture>; 3]) -> Self {
        self.resource_icons = icons;
        self
    }

    /// Original FDF layers replace the synthetic tiled strip when available.
    pub fn with_native_layout(mut self, pieces: Vec<ConsolePiece>) -> Self {
        self.native = pieces;
        self
    }

    /// 附加格子框（尺寸闸：异形忽略 = 保持无框降级，不连坐背板）
    pub fn with_slot_frame(mut self, frame: w3formats::blp::Texture) -> Self {
        if frame.width == FRAME_W && frame.height == FRAME_H {
            self.slot_frame = Some(frame);
        }
        self
    }

    /// 附加小地图框（尺寸闸：只收原生 512×512——环拼源几何按 512 坐标
    /// 系锁定，异形忽略 = 保持程序边框降级，不连坐背板）
    pub fn with_minimap_frame(mut self, frame: w3formats::blp::Texture) -> Self {
        if frame.width == minimap::MM_TILE && frame.height == minimap::MM_TILE {
            self.minimap_frame = Some(frame);
        }
        self
    }

    /// 拼条带：石带逐段平铺铺底，火光以 alpha 叠在下沿（四通道线性
    /// 带混合——与判 SHIP 的预览 mock 同一算法，PIL paste(mask) 同义）
    fn strip(&self) -> Image {
        let w4 = (TILE_W * 4) as usize;
        let sw = (TILE_W * REPS * 4) as usize;
        let stone_h = (STONE_Y1 - STONE_Y0) as usize;
        let mut rgba = vec![0u8; sw * stone_h];
        let row = |y: u32| (y as usize) * w4;
        for r in 0..REPS as usize {
            let dx = r * w4;
            for y in 0..stone_h {
                let (src, dst) = (row(STONE_Y0 + y as u32), y * sw + dx);
                rgba[dst..dst + w4].copy_from_slice(&self.tile.rgba[src..src + w4]);
            }
            for y in 0..(GLOW_Y1 - GLOW_Y0) as usize {
                let src = row(GLOW_Y0 + y as u32);
                let dst = (stone_h - (GLOW_Y1 - GLOW_Y0) as usize + y) * sw + dx;
                for (d, s) in rgba[dst..dst + w4]
                    .as_chunks_mut::<4>()
                    .0
                    .iter_mut()
                    .zip(self.tile.rgba[src..src + w4].as_chunks::<4>().0)
                {
                    blend_over(d, *s);
                }
            }
        }
        Image::new(
            Extent3d {
                width: TILE_W * REPS,
                height: STONE_Y1 - STONE_Y0,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            rgba,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD | RenderAssetUsages::MAIN_WORLD,
        )
    }
}

/// 带 alpha 的单像素叠底（直 alpha 四通道线性混合；石带实心段处
/// 结果恒不透明，凹槽板镂空处按比例透——与预览 mock 逐位一致）
fn blend_over(dst: &mut [u8; 4], src: [u8; 4]) {
    let sa = src[3] as u32;
    for i in 0..4 {
        dst[i] = ((src[i] as u32 * sa + dst[i] as u32 * (255 - sa)) / 255) as u8;
    }
}

/// 挂载期资源（`run` 里注入；缺席 = 命令栏保持色块现状）
#[derive(Resource)]
pub(crate) struct ConsoleSkinRes(pub(crate) ConsoleSkin);

/// 背板标记（测试锚：HudBar 下恰一张，ZIndex 压在 zone 层下）
#[derive(Component)]
pub(crate) struct ConsoleBackdrop;

/// Startup（链在 `setup` 后，auto sync 点保证 HudBar/格子/小地图已落世）：
/// 背板条带作为 HudBar 末挂子节点垫底；格子框铺进每个 [`HudSlot`] 与
/// [`PortraitBox`]；小地图框环扣上 [`MinimapPanel`]。`ZIndex(-1)`（局部
/// 层）= 在 zone/图标兄弟（默认 0）之下、父节点底色之上——石带实心段
/// 盖住旧底色，凹槽板镂空与火光渐变处透出底色成光；框的黑垫盖住格子旧
/// 底色、图标叠黑垫上只露金边环。
#[allow(clippy::too_many_arguments)] // Bevy system parameters for independently filtered UI roots.
pub(crate) fn attach_console_skin(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    skin: Option<Res<ConsoleSkinRes>>,
    bars: Query<Entity, With<HudBar>>,
    slots: Query<Entity, With<HudSlot>>,
    portraits: Query<Entity, With<PortraitBox>>,
    mm_panels: Query<Entity, With<MinimapPanel>>,
    header_buttons: Query<Entity, With<super::header::HeaderButton>>,
    gold_text: Query<Entity, With<GoldText>>,
    lumber_text: Query<Entity, With<LumberText>>,
    food_text: Query<Entity, With<FoodText>>,
    resource_icons: Query<(Entity, &ResourceIcon)>,
) {
    let Some(skin) = skin else { return };
    if let Some(texture) = &skin.0.header_button {
        super::header::attach_texture(&mut commands, &mut images, texture, header_buttons.iter());
    }
    let _ = (gold_text, lumber_text, food_text);
    for (entity, icon) in resource_icons.iter() {
        let index = icon.0;
        let Some(texture) = skin.0.resource_icons.get(index).and_then(Option::as_ref) else {
            continue;
        };
        commands.entity(entity).insert(ImageNode {
            image: images.add(image_from_texture(texture)),
            image_mode: NodeImageMode::Stretch,
            ..default()
        });
    }
    if skin.0.native.is_empty() {
        let strip = images.add(skin.0.strip());
        for bar in &bars {
            spawn_backdrop(&mut commands, &strip, bar);
        }
    } else {
        native::mount(&mut commands, &mut images, &skin.0.native);
        // The native console contains transparent openings. A full-width
        // fallback rectangle would cover both those openings and the artwork.
        for bar in &bars {
            commands
                .entity(bar)
                .insert((BackgroundColor(Color::NONE), BorderColor::all(Color::NONE)));
        }
    }
    if let Some(frame) = &skin.0.slot_frame {
        let frame_img = images.add(image_from_texture(frame));
        for slot in &slots {
            spawn_slot_frame(&mut commands, &frame_img, slot);
        }
        for portrait in &portraits {
            spawn_slot_frame(&mut commands, &frame_img, portrait);
        }
    }
    // Native Tile01 already includes its frame; do not overlay a second ring.
    if !skin.0.native.is_empty() {
        return;
    }
    let Some(frame) = &skin.0.minimap_frame else {
        return;
    };
    // MinimapRoot 登记的就是面板实体（spawn_minimap）——面板即挂框父节点
    let Ok(panel) = mm_panels.single() else {
        return;
    };
    minimap::mount_frame(&mut commands, &mut images, frame, panel, panel);
}

/// 单条挂载（拆出来给 headless 测试直接调用——shop 布线测同款式）
pub(crate) fn spawn_backdrop(commands: &mut Commands, strip: &Handle<Image>, bar: Entity) {
    commands.entity(bar).with_children(|parent| {
        parent.spawn((
            ConsoleBackdrop,
            ImageNode {
                image: strip.clone(),
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            // 满宽满高贴住命令栏；absolute 脱离 flex 流，不挤 zone 布局
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Px(BAR_HEIGHT),
                ..default()
            },
            ZIndex(-1),
        ));
    });
}

/// 格子框层标记（测试锚：HudSlot/PortraitBox 下恰一枚，压图标/文本之下）
#[derive(Component)]
pub(crate) struct SlotFrame;

/// 单格挂框（技能/物品格与头像框同款）：铺满父格（absolute 脱离 flex
/// 流，不挤格内图标/文本布局），`ZIndex(-1)` 压两者之下——黑垫当槽底、
/// 图标叠上、文本最上，与原版 CommandButton 层级一致。
pub(crate) fn spawn_slot_frame(commands: &mut Commands, frame: &Handle<Image>, cell: Entity) {
    commands.entity(cell).with_children(|parent| {
        parent.spawn((
            SlotFrame,
            ImageNode {
                image: frame.clone(),
                image_mode: NodeImageMode::Stretch,
                ..default()
            },
            Node {
                position_type: PositionType::Absolute,
                top: Val::Px(0.0),
                left: Val::Px(0.0),
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            ZIndex(-1),
        ));
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 合成 64×512 贴图：像素 = (x, y, 33, 255)——位置可回推、全不透明
    fn synthetic_tile() -> w3formats::blp::Texture {
        let mut rgba = vec![0u8; (TILE_W * TILE_H * 4) as usize];
        for y in 0..TILE_H {
            for x in 0..TILE_W {
                let i = ((y * TILE_W + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&[x as u8, y as u8, 33, 255]);
            }
        }
        w3formats::blp::Texture {
            width: TILE_W,
            height: TILE_H,
            rgba,
        }
    }

    fn px(t: &w3formats::blp::Texture, x: u32, y: u32) -> [u8; 4] {
        let i = ((y * TILE_W + x) * 4) as usize;
        t.rgba[i..i + 4].try_into().unwrap()
    }

    #[test]
    fn console_skin_gate_rejects_wrong_size() {
        let bad = w3formats::blp::Texture {
            width: 63,
            height: 512,
            rgba: vec![0; 63 * 512 * 4],
        };
        assert!(ConsoleSkin::new(bad).is_none(), "异形贴图必须拒收");
        assert!(ConsoleSkin::new(synthetic_tile()).is_some());
    }

    #[test]
    fn strip_tiles_stone_and_overlays_opaque_glow() {
        let skin = ConsoleSkin::new(synthetic_tile()).unwrap();
        let img = skin.strip();
        let size = img.texture_descriptor.size;
        assert_eq!(
            (size.width, size.height),
            (TILE_W * REPS, STONE_Y1 - STONE_Y0)
        );
        let at = |x: u32, y: u32| -> [u8; 4] {
            let i = ((y * TILE_W * REPS + x) * 4) as usize;
            img.data.as_ref().unwrap()[i..i + 4].try_into().unwrap()
        };
        // 石带顶行来自源 y=200；平铺段边界 x=64 回卷到源 x=0
        assert_eq!(at(0, 0), px(&skin.tile, 0, 200));
        assert_eq!(at(64, 5), px(&skin.tile, 0, 205));
        // 火光实心行（源 y=511 → 条带末行）：整像素覆盖
        assert_eq!(at(10, STONE_Y1 - STONE_Y0 - 1), px(&skin.tile, 10, 511));
    }

    #[test]
    fn glow_blends_over_stone() {
        let mut tile = synthetic_tile();
        // 半透明红 (255,0,0,128) 叠在不透明石上
        let i = ((500 * TILE_W + 20) * 4) as usize;
        tile.rgba[i..i + 4].copy_from_slice(&[255, 0, 0, 128]);
        let skin = ConsoleSkin::new(tile).unwrap();
        let img = skin.strip();
        // 源 y=500 → 条带行 120-(512-500)=108；石底同行 = 源 y=200+108
        let y = (STONE_Y1 - STONE_Y0) - (GLOW_Y1 - 500);
        let i = ((y * TILE_W * REPS + 20) * 4) as usize;
        let got: [u8; 4] = img.data.as_ref().unwrap()[i..i + 4].try_into().unwrap();
        let stone = px(&skin.tile, 20, STONE_Y0 + y);
        let exp = |s: u8, d: u8| ((s as u32 * 128 + d as u32 * 127) / 255) as u8;
        assert_eq!(
            got,
            [
                exp(255, stone[0]),
                exp(0, stone[1]),
                exp(0, stone[2]),
                exp(128, stone[3])
            ],
            "四通道线性带混合（PIL paste(mask) 同义）"
        );
    }

    #[test]
    fn backdrop_binds_under_bar_children() {
        // 布线锁（shop 布线测同款式）：HudBar 下挂 ConsoleBackdrop，
        // ZIndex 压到 zone（默认 0）之下、满宽 × BAR_HEIGHT
        let mut world = bevy::ecs::world::World::new();
        {
            let mut commands = world.commands();
            commands
                .spawn((HudBar, Node::default()))
                .with_children(|p| {
                    p.spawn(Node::default()); // zone 占位（默认 ZIndex）
                });
        }
        world.flush();
        let bar = world
            .query_filtered::<Entity, With<HudBar>>()
            .single(&world)
            .unwrap();
        let strip =
            Assets::<Image>::default().add(ConsoleSkin::new(synthetic_tile()).unwrap().strip());
        {
            let mut commands = world.commands();
            spawn_backdrop(&mut commands, &strip, bar);
        }
        world.flush();
        let mut backs = world.query::<(&ConsoleBackdrop, &ZIndex, &Node)>();
        let (_, z, node) = backs.single(&world).unwrap();
        assert!(
            matches!(z, ZIndex(z) if *z < 0),
            "背板必须在 zone 层之下（局部 ZIndex < 0）"
        );
        assert_eq!(node.height, Val::Px(BAR_HEIGHT));
        assert_eq!(node.width, Val::Percent(100.0));
    }

    fn frame_texture(w: u32, h: u32) -> w3formats::blp::Texture {
        w3formats::blp::Texture {
            width: w,
            height: h,
            rgba: vec![0; (w * h * 4) as usize],
        }
    }

    #[test]
    fn slot_frame_gate_rejects_wrong_size() {
        // 异形框忽略 = 保持无框（格框缺席不连坐背板），64×64 收
        let bad = ConsoleSkin::new(synthetic_tile())
            .unwrap()
            .with_slot_frame(frame_texture(63, 64));
        assert!(bad.slot_frame.is_none(), "异形框必须拒收");
        let good = ConsoleSkin::new(synthetic_tile())
            .unwrap()
            .with_slot_frame(frame_texture(64, 64));
        assert!(good.slot_frame.is_some());
    }

    #[test]
    fn minimap_frame_gate_rejects_wrong_size() {
        // 异形忽略 = 小地图保持程序边框（不连坐背板/格子框），512×512 收
        let bad = ConsoleSkin::new(synthetic_tile())
            .unwrap()
            .with_minimap_frame(frame_texture(511, 512));
        assert!(bad.minimap_frame.is_none(), "异形小地图块必须拒收");
        let good = ConsoleSkin::new(synthetic_tile())
            .unwrap()
            .with_minimap_frame(frame_texture(512, 512));
        assert!(good.minimap_frame.is_some());
    }

    #[test]
    fn slot_frame_binds_full_cell_under_children() {
        // 布线锁：框层铺满父格（100%×100%）且压图标/文本（ZIndex<0）
        let mut world = bevy::ecs::world::World::new();
        let cell = world.spawn(Node::default()).id();
        world.flush();
        let frame = Assets::<Image>::default().add(Image::default());
        {
            let mut commands = world.commands();
            spawn_slot_frame(&mut commands, &frame, cell);
        }
        world.flush();
        let mut frames = world.query::<(&SlotFrame, &ZIndex, &Node)>();
        let (_, z, node) = frames.single(&world).unwrap();
        assert!(
            matches!(z, ZIndex(z) if *z < 0),
            "框层必须在图标/文本之下（局部 ZIndex < 0）"
        );
        assert_eq!(node.width, Val::Percent(100.0));
        assert_eq!(node.height, Val::Percent(100.0));
    }

    #[test]
    fn attach_mounts_backdrop_and_frames_per_cell() {
        // attach 分布锁：一 HudBar 一背板；每 HudSlot/PortraitBox 各一枚
        // SlotFrame；框缺席（slot_frame=None）时格子零挂载
        use crate::input::HudKey;
        use bevy::ecs::system::RunSystemOnce as _;
        let mut world = bevy::ecs::world::World::new();
        world.insert_resource(Assets::<Image>::default());
        world.spawn((HudBar, Node::default()));
        world.spawn((HudSlot(HudKey::Ability(0)), Node::default()));
        world.spawn((HudSlot(HudKey::Item(0)), Node::default()));
        world.spawn((PortraitBox, Node::default()));
        world.insert_resource(ConsoleSkinRes(
            ConsoleSkin::new(synthetic_tile())
                .unwrap()
                .with_slot_frame(frame_texture(64, 64)),
        ));
        world.run_system_once(attach_console_skin).unwrap();
        assert_eq!(world.query::<&ConsoleBackdrop>().iter(&world).count(), 1);
        assert_eq!(world.query::<&SlotFrame>().iter(&world).count(), 3);

        // 框缺席：只有背板，格子不挂
        let mut world2 = bevy::ecs::world::World::new();
        world2.insert_resource(Assets::<Image>::default());
        world2.spawn((HudBar, Node::default()));
        world2.spawn((HudSlot(HudKey::Ability(0)), Node::default()));
        world2.insert_resource(ConsoleSkinRes(ConsoleSkin::new(synthetic_tile()).unwrap()));
        world2.run_system_once(attach_console_skin).unwrap();
        assert_eq!(world2.query::<&ConsoleBackdrop>().iter(&world2).count(), 1);
        assert_eq!(world2.query::<&SlotFrame>().iter(&world2).count(), 0);

        // 小地图框在皮上 + 面板已落世：框环扣上、程序边框归零；
        // 面板未落世时静默跳过不 panic（world2 已覆盖无面板路径）
        let mut world3 = bevy::ecs::world::World::new();
        world3.insert_resource(Assets::<Image>::default());
        world3.spawn((HudBar, Node::default()));
        world3
            .spawn((MinimapPanel, Node::default()))
            .with_children(|p| {
                p.spawn(Node::default()); // 地形占位（默认 ZIndex）
            });
        world3.insert_resource(ConsoleSkinRes(
            ConsoleSkin::new(synthetic_tile())
                .unwrap()
                .with_minimap_frame(frame_texture(512, 512)),
        ));
        world3.run_system_once(attach_console_skin).unwrap();
        assert_eq!(
            world3
                .query::<&crate::app::minimap::MinimapFrame>()
                .iter(&world3)
                .count(),
            1,
            "小地图框应恰好挂一张"
        );
        let mut panels = world3.query_filtered::<&Node, With<MinimapPanel>>();
        let node = panels.single(&world3).unwrap();
        assert_eq!(node.border, UiRect::all(Val::Px(0.0)), "程序边框应归零");
    }
}
