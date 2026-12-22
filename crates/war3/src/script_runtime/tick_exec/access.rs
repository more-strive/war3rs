//! 执行域的宿主接线、状态访问和跨域桥接。

use std::collections::BTreeMap;

use crate::script_runtime::variable_events::GameStateStore;
use crate::tick_consumers::timer_start_e0231;

use super::{
    CameraMarginsPrefs, DialogRecord, FilterFuncRecord, FireTarget, ForceRecord, GroupRecord,
    LocationRecord, MapHostState, PresentationState, RectRecord, SoundRecord, TickExecCore,
    TimedTextRecord, TimerDialogRecord, TimerObject, TriggerJournalOp, UnitRecord,
};

impl TickExecCore {
    /// AI 脚本域只读视图（E-0330 AI1–AI8）。
    pub fn ai(&self) -> &crate::world_runtime::ai::AiWorldState {
        &self.ai
    }

    /// AI 脚本域可变视图（E-0330 AI1–AI8；宿主/测试显式注入面）。
    pub fn ai_mut(&mut self) -> &mut crate::world_runtime::ai::AiWorldState {
        &mut self.ai
    }

    /// 单位状态与属性域只读视图（E-0318 U1–U8）。
    pub fn unit_attrs(&self) -> &crate::world_runtime::unit_attrs::UnitAttrState {
        &self.unit_attrs
    }

    /// 单位状态与属性域可变视图（E-0318 U1–U8）。
    pub fn unit_attrs_mut(&mut self) -> &mut crate::world_runtime::unit_attrs::UnitAttrState {
        &mut self.unit_attrs
    }

    /// 安装真实 SLK `init 块` 类型表（E-0336 增补（UANIM-EV6）面⑤ C-EV6-5；消费注记五
    /// 沿留⑤接线，2026-12-09 UNIT-ATTR-AEGM-W）：宿主供给面（先例
    /// `install_hero_misc`），幂等覆盖。安装后 [`Self::mark_creation_station`] 与
    /// [`Self::mark_direct_birth_station`] 登记载荷即按单位型别填充 SLK 真值
    /// （未命中类型表退 `0`/`0.0f`＝F5-3/E4-1；未安装退缺省零＝EV6 前现状保守形）。
    /// 供给站=`WorldEntryChain::assemble_prelude` 库侧输入站（与运动链速度表同站，
    /// 不新增供给阶段）；会话对象档 `.w3u` 对五列的单图覆写按 init_slk 模块头契约
    /// 留上层显式条目录入（[`crate::world_runtime::unit_anim::init_slk::UnitInitTable::insert`]）。
    pub fn install_unit_init_table(
        &mut self,
        table: crate::world_runtime::unit_anim::init_slk::UnitInitTable,
    ) {
        self.unit_init_table = Some(table);
    }

    /// 已安装的 SLK `init 块` 类型表只读视图（`None`＝宿主未供给）。
    pub fn unit_init_table(
        &self,
    ) -> Option<&crate::world_runtime::unit_anim::init_slk::UnitInitTable> {
        self.unit_init_table.as_ref()
    }

    /// 镜头与战争迷雾域只读视图（E-0323 C1–C5）。
    pub fn camera_fog(&self) -> &crate::world_runtime::camera_fog::CameraFogState {
        &self.camera_fog
    }

    /// 镜头与战争迷雾域可变视图（E-0323 C1–C5）。
    pub fn camera_fog_mut(&mut self) -> &mut crate::world_runtime::camera_fog::CameraFogState {
        &mut self.camera_fog
    }

    /// 可破坏物/装饰物/可跟踪物＋声音/音乐域只读视图（E-0324 D1–D5）。
    pub fn doodad_audio(&self) -> &crate::world_runtime::doodad_audio::DoodadAudioState {
        &self.doodad_audio
    }

    /// 可破坏物/装饰物/可跟踪物＋声音/音乐域可变视图（E-0324 D1–D5）。
    pub fn doodad_audio_mut(
        &mut self,
    ) -> &mut crate::world_runtime::doodad_audio::DoodadAudioState {
        &mut self.doodad_audio
    }

    /// 玩家/触发器/几何/计时器域只读视图（E-0327 P1–P5）。
    pub fn player_trig_geom(&self) -> &crate::world_runtime::player_trig_geom::PlayerTrigGeomState {
        &self.player_trig_geom
    }

    /// 玩家/触发器/几何/计时器域可变视图（E-0327 P1–P5）。
    pub fn player_trig_geom_mut(
        &mut self,
    ) -> &mut crate::world_runtime::player_trig_geom::PlayerTrigGeomState {
        &mut self.player_trig_geom
    }

    /// 触发指定单位 `CBuffTimedLife` 到期致死链（E-0327 D4.7：`0xd01c4 -> vt+0x1a8 -> SetWidgetLife(0.0f)`）。
    pub fn expire_unit_timed_life(&mut self, unit: i32) -> bool {
        crate::script_runtime::player_trig_geom_natives::expire_unit_timed_life(self, unit)
    }

    pub(crate) fn alloc_rect_crate(&mut self, rec: RectRecord) -> i32 {
        let h = self.next_rect_handle;
        self.next_rect_handle = self.next_rect_handle.wrapping_add(1);
        self.rects.insert(h, rec);
        h
    }

    pub(crate) fn family_now_crate(&self) -> f32 {
        self.family_now()
    }

    /// 族1 节点序号分配（与 JASS 定时器共用一处计数器——同一族堆内 seq 必须
    /// 唯一，`targets` 键域不得撞车）。
    pub(crate) fn next_node_seq_crate(&mut self) -> u32 {
        self.next_node_seq()
    }

    /// 登记族1 订阅目标（AI 线程定时器面：`FireTarget::AiThread`）。
    pub(crate) fn set_fire_target(&mut self, seq: u32, target: FireTarget) {
        self.targets.insert(seq, target);
    }

    /// 除名族1 订阅目标（作废/回收）。
    pub(crate) fn clear_fire_target(&mut self, seq: u32) {
        self.targets.remove(&seq);
    }

    /// 作废族1 堆内某 seq 的节点（`[node+0x10] |= 0x10000`——T04 真字节：
    /// 旧节点留在堆里直到被弹出，弹出时使能门不过＝零 fire 零重臂）。
    pub(crate) fn cancel_family1_seq(&mut self, seq: u32) -> bool {
        let mut hit = false;
        for node in self.timer_domain.families[0]
            .heap
            .iter_mut()
            .filter(|n| n.seq_014 == seq)
        {
            node.flags_010 |= crate::tick_consumers::NODE_CANCELLED_FLAG_010;
            hit = true;
        }
        hit
    }

    /// 世界活跃门读数（`CAiThread::OnTimer` 首门）。
    pub(crate) fn ai_world_active(&self) -> bool {
        self.ai_world_active
    }

    /// 世界活跃门写面（宿主在世界建成后置真——stopmap 车道 F_WORLD 站）。
    pub fn set_ai_world_active(&mut self, active: bool) {
        self.ai_world_active = active;
    }

    /// 取走桥内字面量串表（AI 线程运行窗切表用；调用点负责复原）。
    pub(crate) fn take_literal_strings(&mut self) -> Vec<String> {
        std::mem::take(&mut self.literal_strings)
    }

    pub(crate) fn rearm_timer_node_crate(&mut self, handle: i32, duration: f32, periodic: bool) {
        let seq = self.next_node_seq();
        // 重挂面（ResumeTimer 0x6f227e90 形）＝`[timer+0x24]` 容器
        // CAgentTimerExtended 同体（E-0264 增补十二：两通道同一 slot2 体
        // 0x6f0430d0——层装填/eps 钳对本面同形；extended=false 为通道来源
        // 记录参，TIMER-EV2 ⑥「分层臂=TimerStart 通道专用」旧读勘误候选）。
        let face = timer_start_e0231(self.family_now(), duration, periodic, seq, true, false);
        let due = face.node.due_04;
        self.targets.insert(seq, FireTarget::Timer { handle });
        self.timer_domain.insert(0, face.node);
        self.journal_push(TriggerJournalOp::Family1Armed {
            node_seq: seq,
            due,
            periodic,
        });
    }

    /// 统一声音句柄分配（与既有 `CreateMIDISound`/`CreateSoundFromLabel` 共用 `SOUND_HANDLE_BASE` 序）。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn alloc_sound_handle(
        &mut self,
        midi: bool,
        label_id: i32,
        looping: bool,
        is_3d: bool,
        stop_when_done: bool,
        fade_in: i32,
        fade_out: i32,
    ) -> i32 {
        let h = self.next_sound_handle;
        self.next_sound_handle += 1;
        self.sounds.insert(
            h,
            SoundRecord {
                midi,
                label_id,
                looping,
                is_3d,
                stop_when_done,
                fade_in,
                fade_out,
                ..SoundRecord::default()
            },
        );
        h
    }

    pub(crate) fn adjust_player_food_used(&mut self, slot: i32, delta: i32) {
        let entry = self
            .player_states
            .entry((
                slot,
                crate::world_runtime::economy::player_state::RESOURCE_FOOD_USED,
            ))
            .or_insert(0);
        *entry = entry.wrapping_add(delta);
    }

    pub(crate) fn typed_unit_id(&self, name: &str) -> Option<i32> {
        self.typed_unit_names.get(name).copied()
    }

    pub(crate) fn typed_unit_name_of_id(&self, fourcc: i32) -> Option<&str> {
        self.typed_unit_names
            .iter()
            .find(|(_, &v)| v == fourcc)
            .map(|(k, _)| k.as_str())
    }

    pub(crate) fn groups_contains(&self, g: i32) -> bool {
        self.groups.contains_key(&g)
    }

    pub(crate) fn group_add_member(&mut self, g: i32, u: i32) {
        if let Some(grp) = self.groups.get_mut(&g) {
            if !grp.members.contains(&u) {
                grp.members.push(u);
            }
        }
    }

    pub(crate) fn group_remove_member(&mut self, g: i32, u: i32) {
        if let Some(grp) = self.groups.get_mut(&g) {
            grp.members.retain(|&m| m != u);
        }
    }

    pub(crate) fn group_replace_members(&mut self, g: i32, members: Vec<i32>) {
        self.groups.insert(
            g,
            GroupRecord {
                members,
                destroy_requested: false,
            },
        );
    }

    pub(crate) fn journal_push_crate(&mut self, op: TriggerJournalOp) {
        self.journal_push(op);
    }

    pub(crate) fn create_unit_world_crate(
        &mut self,
        owner_slot: Option<i32>,
        unit_id: i32,
        x: f32,
        y: f32,
        face: f32,
    ) -> i32 {
        self.create_unit_world(owner_slot, unit_id, x, y, face)
    }

    /// 视觉环境与特效域只读视图（E-0313 E1–E6）。
    pub fn fx_env(&self) -> &crate::world_runtime::fx_env::FxEnvState {
        &self.fx_env
    }

    /// 视觉环境与特效域可变视图（E-0313 E1–E6）。
    pub fn fx_env_mut(&mut self) -> &mut crate::world_runtime::fx_env::FxEnvState {
        &mut self.fx_env
    }

    /// 游戏缓存/同步存储/哈希表＋存档句柄序列化域只读视图（E-0319 H1–H6）。
    pub fn cache_hashtable(&self) -> &crate::world_runtime::cache_hashtable::CacheHashtableState {
        &self.cache_hashtable
    }

    /// 游戏缓存/同步存储/哈希表＋存档句柄序列化域可变视图（E-0319 H1–H6）。
    pub fn cache_hashtable_mut(
        &mut self,
    ) -> &mut crate::world_runtime::cache_hashtable::CacheHashtableState {
        &mut self.cache_hashtable
    }

    pub(crate) fn rect_of(&self, handle: i32) -> Option<RectRecord> {
        self.rects.get(&handle).copied()
    }

    pub(crate) fn game_ui_alive(&self) -> bool {
        self.game_ui_alive
    }

    /// 地形通行与形变＋Widget 域只读视图（E-0314 T1–T5）。
    pub fn terrain_widget(&self) -> &crate::world_runtime::terrain_widget::TerrainWidgetState {
        &self.terrain_widget
    }

    /// 地形通行与形变＋Widget 域可变视图（E-0314 T1–T5）。
    pub fn terrain_widget_mut(
        &mut self,
    ) -> &mut crate::world_runtime::terrain_widget::TerrainWidgetState {
        &mut self.terrain_widget
    }

    /// `SetReservedLocalHeroButtons` headless 占位读面（E-0308 H6）。
    pub fn reserved_local_hero_buttons(&self) -> i32 {
        self.reserved_local_hero_buttons
    }

    /// 任务/排行榜/多面板域读面（E-0311 Q1–Q6：三容器＋HUD 仲裁状态）。
    pub fn quest_board(&self) -> &crate::world_runtime::quest_board::QuestBoardState {
        &self.quest_board
    }

    /// 任务/排行榜/多面板域写面（HUD 线显式输入：任务框开合 `[gui+0x1b4]==[gui+0x240]`、
    /// `[gui+0x1ac]` 阻塞门读数等）。
    pub fn quest_board_mut(&mut self) -> &mut crate::world_runtime::quest_board::QuestBoardState {
        &mut self.quest_board
    }

    /// wts 串表条目供给（E-0311 Q1 TRIGSTR 展开的表查面——`FUN_6f6d7e70` 装载体未落码）。
    pub fn set_wts_entry(&mut self, index: i32, text: &str) {
        self.quest_board.wts.insert(index, text.to_string());
    }

    /// 玩家队色供给（`FUN_6f3266a0` 读取体未入档——`LeaderboardAddItem` 缺省双色的显式供给面）。
    pub fn set_player_team_color(&mut self, slot: i32, argb: u32) {
        self.quest_board.team_colors.insert(slot, argb);
    }

    /// 字面量串表取文本（`S` 实参桥内解析面；越界/运行期串 id＝`None`）。
    pub(crate) fn literal_text(&self, id: i32) -> Option<&str> {
        usize::try_from(id)
            .ok()
            .and_then(|i| self.literal_strings.get(i))
            .map(String::as_str)
    }

    /// 字面量串表同内容 id（native 返回串的 intern 面）。
    pub(crate) fn literal_string_id(&self, text: &str) -> Option<usize> {
        self.literal_strings.iter().position(|t| t == text)
    }

    /// 会话宿主单例读面（config 体面写域——players/teams/placement/
    /// name/description/起始位置表）。
    pub fn map_host(&self) -> &MapHostState {
        &self.map_host
    }

    /// 呈现域读面（main 体面写域——day/night 模型/music/camera bounds）。
    pub fn presentation(&self) -> &PresentationState {
        &self.presentation
    }

    /// GetCameraMargin 偏好输入写面（显式输入——运行期用户配置的产品注入口）。
    pub fn camera_margins_mut(&mut self) -> &mut CameraMarginsPrefs {
        &mut self.camera_margins
    }

    /// 声音域读面（增补X——创建/运行记录）。
    pub fn sounds(&self) -> &BTreeMap<i32, SoundRecord> {
        &self.sounds
    }

    /// NewSoundEnvironment 记录读面（E-0269 §7——最近环境串 id）。
    pub fn sound_environment(&self) -> Option<i32> {
        self.sound_environment
    }

    /// 单位域读面（增补Y——创建/四 setter 记录）。
    pub fn units(&self) -> &BTreeMap<i32, UnitRecord> {
        &self.units
    }

    /// GetFloatGameState 显式输入注入口（增补X——键=fgamestate 枚举值，
    /// 引擎仅 param==2 特例 wired）。
    pub fn set_float_game_state(&mut self, state: i32, value: f32) {
        self.float_game_states.insert(state, value);
        if state == 2 {
            self.fx_env.daynight.time_of_day = value;
        }
    }

    /// GameState 格容器只读面（E-0248——差报带/双线格值对账）。
    pub fn game_states(&self) -> &GameStateStore {
        &self.game_states
    }

    /// GetCameraBound* 折叠域显式输入注入口（增补X——[MinY,MinX,MaxY,MaxX]
    /// 对应管理器 +0x4cc/+0x4d0/+0x4d4/+0x4d8）。
    pub fn set_camera_bound_folds(&mut self, folds: [f32; 4]) {
        self.camera_bound_folds = Some(folds);
    }

    // ===== E-0245 四族容器域读写面 =====

    /// 联盟域读面（键=(源玩家槽, alliancetype)→+0x78 位掩码）。
    pub fn alliance_mask(&self, source: i32, alliancetype: i32) -> u32 {
        self.alliances
            .get(&(source, alliancetype))
            .copied()
            .unwrap_or(0)
    }

    /// 联盟域记录数（惰建面：首次写=域根+per-type 单元建）。
    pub fn alliances_len(&self) -> usize {
        self.alliances.len()
    }

    /// 会话宿主写面（E-0245 读侧显式注入：slot_states/session_controllers/
    /// game_speed/fog 双/version）。
    pub fn map_host_mut(&mut self) -> &mut MapHostState {
        &mut self.map_host
    }

    /// +0xf0 胜负布尔格读面（FUN_6f24cf30 写域）。
    pub fn verdict_cell(&self, slot: i32) -> bool {
        self.verdict_cells.get(&slot).copied().unwrap_or(false)
    }

    /// IsPlayerObserver（E-0269 增补段，FUN_6f1e8170）与 HUD（E-0333 H4）
    /// 共用 player+0xf0 的观察者输入。IntMini 实例挂接沿留，沿用脚本侧缺省。
    pub fn player_observer(&self, slot: i32) -> bool {
        self.player_observers.get(&slot).copied().unwrap_or(false)
    }

    /// 玩家 state 值读面（SetPlayerState 写域——state 代理寻址未逐③，
    /// 产品=值表）。
    pub fn player_state(&self, slot: i32, state: i32) -> Option<i32> {
        self.player_states.get(&(slot, state)).copied()
    }

    /// Sparse, encoded player-state cells shared by script and engine writes.
    pub fn player_states(&self) -> &BTreeMap<(i32, i32), i32> {
        &self.player_states
    }

    /// Observer inputs for slots without an explicit observer state cell.
    pub fn player_observers(&self) -> &BTreeMap<i32, bool> {
        &self.player_observers
    }

    /// force 容器读面（键=句柄）。
    pub fn forces(&self) -> &BTreeMap<i32, ForceRecord> {
        &self.forces
    }

    /// filterfunc 容器读面（键=句柄）。
    pub fn filterfuncs(&self) -> &BTreeMap<i32, FilterFuncRecord> {
        &self.filterfuncs
    }

    /// rect 容器读面（键=句柄）。
    pub fn rects(&self) -> &BTreeMap<i32, RectRecord> {
        &self.rects
    }

    /// 科技 per-tech 记录读面（[记录+0x18]=max——键=(玩家槽, techId)）。
    pub fn tech_max_allowed(&self, slot: i32, tech_id: i32) -> Option<i32> {
        self.tech_max_allowed.get(&(slot, tech_id)).copied()
    }

    /// 科技等级查询域注入面（GetPlayerTechResearched 的 E-0229 objdb 依赖
    /// 接口注入——键=(玩家槽, techId)→等级）。
    pub fn set_tech_level(&mut self, slot: i32, tech_id: i32, level: i32) {
        self.tech_levels.insert((slot, tech_id), level);
    }

    // ===== E-0253 首批消费域读写面 =====

    /// location 容器读面（键=句柄）。
    pub fn locations(&self) -> &BTreeMap<i32, LocationRecord> {
        &self.locations
    }

    /// timerdialog 容器读面（键=句柄）。
    pub fn timer_dialogs(&self) -> &BTreeMap<i32, TimerDialogRecord> {
        &self.timer_dialogs
    }

    /// dialog 容器读面（E-0278 面①：键=dialog 句柄）。
    pub fn dialogs(&self) -> &BTreeMap<i32, DialogRecord> {
        &self.dialogs
    }

    /// timer 容器读面（E-0292 消费：键=timer 句柄；destroy_requested
    /// 一次性旗标观测）。
    pub fn timers(&self) -> &BTreeMap<i32, TimerObject> {
        &self.timers
    }

    /// 按钮句柄→(dialog 句柄, 添加序) 读面（E-0278 面①）。
    pub fn dialog_buttons(&self) -> &BTreeMap<i32, (i32, usize)> {
        &self.dialog_buttons
    }

    /// 限时文本记录读面（E-0278 面②：追加序=调用序）。
    pub fn timed_texts(&self) -> &[TimedTextRecord] {
        &self.timed_texts
    }

    /// 玩家暴露掩码读面（E-0278 面⑥：[player+0x328] 域）。
    pub fn player_cripple_masks(&self) -> &BTreeMap<i32, u16> {
        &self.player_cripple_masks
    }
}
