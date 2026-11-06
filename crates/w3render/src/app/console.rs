//! HUD 控制台真图背板（美术链）：把宿主抽出的 `HumanUITile04` 拼成
//! 命令栏条带，垫在 [`HudBar`] 的 zone 层之下。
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
//! 同量级）。分层照 [`crate::loading::LoadingScreen`] 先例：宿主
//! （w3cli art 层）抽图解码，本模块做像素加工与挂载——w3render 不碰
//! w3mpq。缺席（未传 `--art`/档缺失/尺寸异形）全链降级回半透明色块，
//! 美术是增益不是门槛。

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::hud::{HudBar, BAR_HEIGHT};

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

/// 控制台皮：宿主从游戏 MPQ 抽出的原生 Tile04。挂载时在客户端
/// [`Self::strip`] 裁剪平铺成条带——抽取在宿主，像素加工在这层。
pub struct ConsoleSkin {
    tile: w3formats::blp::Texture,
}

impl ConsoleSkin {
    /// 尺寸闸：只收原生 64×512（异形 = None，全链降级回色块）
    pub fn new(tile: w3formats::blp::Texture) -> Option<Self> {
        (tile.width == TILE_W && tile.height == TILE_H).then_some(Self { tile })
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

/// Startup（链在 `setup` 后，auto sync 点保证 HudBar 已落世）：把条带
/// 作为 HudBar 末挂子节点垫底。`ZIndex(-1)`（局部层）= 在 zone 兄弟
/// （默认 0）之下、父节点底色之上——石带实心段盖住旧底色，凹槽板
/// 镂空与火光渐变处透出底色成光。
pub(crate) fn attach_console_skin(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    skin: Option<Res<ConsoleSkinRes>>,
    bars: Query<Entity, With<HudBar>>,
) {
    let Some(skin) = skin else { return };
    let strip = images.add(skin.0.strip());
    for bar in &bars {
        spawn_backdrop(&mut commands, &strip, bar);
    }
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
}
