//! 读档局会话面（E-0338 LMLOAD-EV S5 存档局支产品投影＋S7 存档名安装体；
//! 写码窗 LMLOAD-SAVEDGAME-W 2026-12-11）。
//!
//! # 证据契约（四段式）
//!
//! ① 定位：装载执行体 `FUN_6f282fc0` 存档局支（门 `[ecx+0xa0]&0x200`→**不调
//! 装载核**，E-0338 G3-2）与存档名安装 `FUN_6f1bfba0`（S7）的产品承载——LAN
//! 读档交接（屏 10 选中 `.w3z`，`return_screen=10`）接进
//! [`crate::game_session::LoadSession`] 的路由面与 S5 安装记录投影。
//! ② 证据锚：E-0338（`docs/evidence/e0338.md`）G3-2＋增补 LMLOAD-EV S5/S7；
//! 钉值摘要 `evidence/summaries/e0338ev4-lmload-ev.txt`（110/110 PASS，sha256
//! `226a1d8e…5658c`；探针 `probe_e0338ev4_lmload_ev.py`，raw
//! `out-20261211051404-e0338e-lmload-bodies-mxyd.json`）。读面原语域＝E-0329③
//! `FUN_6f2dbb90`（CSaveGame 构造→`FUN_6f22fb40(path)` 读→`FUN_6f1c62b0`
//! 地图路径；`glue::sp_meta` 同源消费件）。
//! ③ 机械转录：本模块只承载 S5/S7 已建立面（门序/安装序/字段地址）——字段值
//! 按读面产物投影（存档名=交接路径、地图路径=存档嵌入 HM3W 容器名域），不
//! 发明未证域的产品值。
//! ④ UNPROVEN 边界：`FUN_6f283320` 12 参形逐参语义名（`+0x379/+0x37c/+0x404`
//! 实参域与 `[+0x430]` 失配门值域＝未决③沿留）不建模不评；`FUN_6f2c5980`
//! （LMLoad 存档装载准备）体未取＝洞登记——产品读面复用 CSaveGame 读原语域
//! （E-0329③ 同域），不冒充其体内序；存档内容→世界状态应用＝`world_state`
//! 域沿留（本面只携带 [`crate::save::SavegameContent`] wire 面，不派生单位/
//! 触发器行为；分段帧=模型层，E-0119 未决⑤——真版 `.w3z` 读失败＝装载链
//! 显式 `SessionError::SaveRead`，不静默）。

use std::path::Path;

/// 存档局门位（S5 门 `[ecx+0xa0]&0x200`，站 0x6f283016/0x6f28301c；与
/// [`crate::game_session::loadchain::LOAD_EXEC_SAVED_GAME_BIT`] 单源对合——
/// 编译期同值，漂移即编译红）。
pub const SAVED_GAME_GATE_BIT: u32 =
    crate::game_session::loadchain::LOAD_EXEC_SAVED_GAME_BIT;

/// S5 存档局支安装记录（`FUN_6f282fc0` 置位支成功路径写序投影；headless）。
///
/// 未建模域（不猜）：`[obj+0x48]=[setup+0x3e4]`、`FUN_6f212450([byte
/// setup+0x379]∨1)`、`[obj+0x38]=[setup+0x37c]` 三写的产品值＝`+0x3e4/+0x379/
/// +0x37c` 语义名未证（未决③）——本记录只承载已建立面；`[ecx+0x3c]==[setup+
/// 0x430]` 失配门（站 0x6f2830df，失配直返＝零装载）同域沿留。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SavedGameSetupInstall {
    /// `[setup+0x400]` 存档名在场门（S5 门×4 站 0x6f2830e7/0x6f28312b/
    /// 0x6f283146/0x6f28316e；`FUN_6f1bfba0` `cmp dword [ecx+0x400],0` 同域）。
    /// 本路由读面成功后才落记录 ⇒ 恒真=在场支；缺席支（`FUN_6f051310(0)` 清）
    /// 为原版 setup 缺名形，产品路由不可达（读失败已在链上显式止步）。
    pub save_name_present: bool,
    /// `FUN_6f1bfba0` 在场支安装（S7：`lea eax,[ecx+0x424]`→`FUN_6f0512e0`）；
    /// 值=交接存档路径（屏 10 选中名）。
    pub save_name_installed: String,
    /// `FUN_6f051310(FUN_6f1c62b0())` 地图路径 getter 二次安装（S5；`+0x3e4`
    /// 域）＝存档嵌入地图路径（sp_meta `content.map.map_name` 同源读面）。
    pub map_path_installed: String,
    /// `setup+0x348..0x364` 32B `movdqu` 名拷贝安装（S5 站 0x6f283105；在场支
    /// 才执行——站 0x6f283105 在 `+0x400!=0` 支内）。
    pub name_buffer_installed: bool,
}

/// 读档局会话面（[`crate::game_session::GameSession`] 附属；`None`=常规局）。
///
/// 语义边界：`content`＝`save::SavegameContent` wire 面携带——世界相位后的
/// 状态应用（单位/时钟/触发器恢复）＝`world_state` 域既有沿留，本面不派生
/// 任何游戏行为（登记不造；E-0338 增补 ③ 产品差距 4 口径不变）。
#[derive(Debug, Clone, PartialEq)]
pub struct SavedGameSessionFace {
    /// S5/S7 安装记录。
    pub install: SavedGameSetupInstall,
    /// 存档内容 wire 面（`save::SavegameContent`；分段帧=模型层——E-0119
    /// 未决⑤，不冒充真版 `.w3z` 等价物）。
    pub content: crate::save::SavegameContent,
}

/// S5 安装记录投影（本路由唯一可达支＝在场支：读面成功才落记录）。
///
/// 值源（全已建立）：存档名＝交接路径（`FUN_6f1bfba0` 在场支安装域）；地图
/// 路径＝存档嵌入 HM3W 容器名域（`FUN_6f1c62b0` getter 读面——`glue::sp_meta`
/// `extract_w3z_metadata` 同一域）；名拷贝＝32B `movdqu` 在场支安装位。
pub fn setup_install(
    save_path: &Path,
    content: &crate::save::SavegameContent,
) -> SavedGameSetupInstall {
    SavedGameSetupInstall {
        save_name_present: true,
        save_name_installed: save_path.display().to_string(),
        map_path_installed: String::from_utf8_lossy(&content.map.map_name).into_owned(),
        name_buffer_installed: true,
    }
}

/// 存档嵌入地图路径（`FUN_6f1c62b0` getter 域；lossy——装载链只做空与尾缀
/// 比较，口径同 [`crate::game_session::load`] 链输入）。
pub fn embedded_map_path(content: &crate::save::SavegameContent) -> String {
    String::from_utf8_lossy(&content.map.map_name).into_owned()
}

/// 编译期对合锚（门位单源；`loadingpump::GAME_TYPE_FLAGS_SAVED_GAME` 同值
/// 异域注记维持 E-0338 验收注记口径）。
const _: () = assert!(
    SAVED_GAME_GATE_BIT == crate::glue::loadingpump::GAME_TYPE_FLAGS_SAVED_GAME,
    "存档局门位与 loadingpump 带门单一对合锚破坏"
);

#[cfg(test)]
mod tests {
    use super::*;

    /// 门位单源三面对合（loadchain/loadingpump/savedgame 同值 0x200）。
    #[test]
    fn gate_bit_single_source() {
        assert_eq!(SAVED_GAME_GATE_BIT, 0x200);
        assert_eq!(
            SAVED_GAME_GATE_BIT,
            crate::game_session::loadchain::LOAD_EXEC_SAVED_GAME_BIT
        );
        assert_eq!(
            SAVED_GAME_GATE_BIT,
            crate::glue::loadingpump::GAME_TYPE_FLAGS_SAVED_GAME
        );
    }

    /// S5 安装记录投影（在场支值域＝已建立面）。
    #[test]
    fn setup_install_present_branch() {
        let content = crate::save::SavegameContent {
            map: crate::save::MapSessionFace {
                map_name: b"Maps\\(2)BootyBay.w3m".to_vec(),
                ..Default::default()
            },
            ..Default::default()
        };
        let install = setup_install(Path::new("Save\\Profile1\\a.w3z"), &content);
        assert!(install.save_name_present);
        assert_eq!(install.save_name_installed, "Save\\Profile1\\a.w3z");
        assert_eq!(install.map_path_installed, "Maps\\(2)BootyBay.w3m");
        assert!(install.name_buffer_installed);
        assert_eq!(
            embedded_map_path(&content),
            "Maps\\(2)BootyBay.w3m",
            "嵌入地图路径 getter 域"
        );
    }
}
