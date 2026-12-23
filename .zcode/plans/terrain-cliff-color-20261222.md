# 对局地形集的悬崖颜色 2026-12-22

## 写前证据与契约

目标为修复用户指出的台阶、崖壁及其底面色差。复核 War3.exe 487622dfee2dcdb994fa71ea590e60bd165b6183164dede8dacc2f8c7ee5e0f2，Game.dll e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a，Storm.dll f8f519cfaa6275a5172a014f0abed2212284390a33f1194677155a7d408e63eb。
E-0231a、E-0260y3 的归一反编译同体 FUN_6f76ee40，E-0165ev 0x6f76ee73，E-0212 A13。核对原版指令，局部 w3i 基址 ebp−3988h，0x6f76ee8b 从 ebp−3544h 取 byte，偏移正为 +444h，0x6f76eea4 用 "%c.mpq" 拼名，0x6f76eec3 调 Storm!293(0,name,6,4,&6fbee128)。E-0044 的 22c72..75 写键，E-0098 的嵌套块门与偏移，E-0130 生效链。按 Patch(8)→地形集(6)→Local(3)→X(1)→基础(0) 读取。未提供字母、嵌套卷缺失或被 1ff00h 拒绝时原四档顺序不变。只给对局地形装配使用，不改菜单或全局挂载。
E-0300 O 契约 2、增补八 E.8：CliffTypes.slk 的 texDir 和 texFile 组合路径及 replaceable 11 替换机制不变。输入为 testdata/DotA v6.83d.w3x（外档 326d7ea8fb2bf20bd540259ebc3e80d398cf1be79fe1827691927c9008107495），w3i 哈希 91613c2a26945ee795a080e4ea3504869d352498ef5c972e2200fe97e6d0b60d，byte_444=67。war3@9c594fb5 读 War3x.mpq 块 475，C.mpq 偏移 41936086、长度 2302821、flags 80000000h。预期 ReplaceableTextures\Cliff\Cliff0.blp / Cliff1.blp 经 Archive::open_at、decode_blp_bytes(0)、rgba8_payload 后分别为 78582602ad624ad15a536b12a5247930b678f686a4bb90b48c1ff1f73369b554 和 299c166fdfc6796d5d40aca04bcb084a83a29c785da97b2882a6b9bfe8f01ebd。核对地图档无同名覆盖，普通地面贴图仍走原链。另测缺档、其他字母、菜单与直入共用绑定。未决为场景光照和视野遮罩独立链。
## 回归契约补充

game_session_e0212 的 DotA 回落用例原接受两种容器，却都校验第一份脚本长度。按 E-0323 双身份记录与 E-0212 保留完整 SHA-256 门，f7bbaad8… 对应 3169637、326d7ea8… 对应 3026043，装载、扫描、调用均按各自值锁定。新增同一会话 w3i 地形字母核对。render_terrain_cliff_band 的 Booty Bay 用例，既有 geoset 行数值保留，按入口已有的 ground_textures 字段补齐，崖带主体数按实际入带 2413 件验收。无生产脚本行为更改。

## 实现与复用

- game_session/load.rs 从既有 mapload::parse_w3i_info 产物透传 byte_444，不重读地图。assetflow.rs::open_terrain 复用 objdb::EFFECTIVE_CHAIN、AssetFlow::open/read_asset 与 mpq::Archive::find/open_at。mpq/chain/reopen.rs 的模型 volume=None，无法直接读内层表，故按同一块门用 open_at 读父档内偏移。mpq::lookup::block_access_rejected 另带流式查询门，非此处 293 固定块门。bin/game_client/world_build.rs 的水体、地面、崖模型与崖带共享本次装配的同一资源链，完成即释放。未按 DotA 硬编码名称，未改颜色系数、着色器或几何。
- tests/assetflow_e0157.rs 复用 tests/common::sha256 和套件 hex；bin 的真实入口复用 loader::installroot::{Sha256,hex_lower}。改前相同入口 Cliff0 解码哈希 55148e46…ded09（通用版本）不符。原四档平均 RGB 为 (134,97,61)、(70,114,45)，C.mpq 为 (34,49,44)、(16,47,28)，均按 mip0 全部纹素算术均值向下取整，数值仅作诊断。资源原始哈希、地址及范围见 E-0130 未决④局部闭合节。

## 验证结果

cargo check -p war3 --lib --bin game_client 通过，现有 12 条未使用告警。cargo test -p war3 定向 game_client 的 dota_scene_entry_parity 与 top_hud_dota_play 2/2，assetflow_e0157 10/10，mpq_chain_baseline_e0093_e0098 7/7，render_terrain_geoset_e0300 11/11，render_terrain_water_e0300 11/11。game_session_e0212 8/9 与 render_terrain_cliff_band 7/8 初败见回归契约，修正旧断言后 9/9、8/8，evidence_index_format 6/6。合计 64 个定向用例通过。本地只有 326d7ea8… 地图，另一个脚本长度保留登记值，未在本机复测。
自产 game_client.exe --headless --open-gate --frames 60，DotA 槽 1，退出 0，WARP 末帧呈现一次，live_violations=0，崖主体 2233 次，纹理两类均解析，无缺省，水 45/45。未执行 War3.exe、未附加、无新 REA job、无截图判读。全量未跑（多窗口令）。场景昼夜光照、投影阴影与战争迷雾仍为独立未决项。
