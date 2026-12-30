//! 对局窗口事件分流、HUD/世界点选与命令输入。

use war3::camstate::{KeyScrollState, MousePanState};
use war3::game_hud::minimap::interaction::{
    MinimapDrag, MinimapPanTarget, MinimapPress, BUTTON_LEFT,
};
use war3::game_hud::HudRuntime;
use war3::game_input::winit_host::WinitInputHost;
use war3::netcmd::SendGateReadings;
use winit::event::WindowEvent;
use winit::event_loop::ActiveEventLoop;

use super::super::cmd_sale;
use super::super::cmd_tooltip;
use super::super::game_camera;
use super::super::match_menu::{Exit as MenuExit, MatchMenu};
use super::ClientApp;

impl ClientApp {
    pub(super) fn handle_window_event(
        &mut self,
        event_loop: &ActiveEventLoop,
        window_id: winit::window::WindowId,
        event: WindowEvent,
    ) {
        let own = self
            .gfx
            .as_ref()
            .is_some_and(|g| g.window.id() == window_id);
        if !own {
            return;
        }
        if collect_window_input(
            &mut self.match_menu,
            &self.hud,
            &mut self.input,
            &mut self.mouse_pan,
            &event,
        ) {
            if self.match_menu.is_modal() {
                self.minimap_cancel_capture("modal");
                // Releases while modal are consumed, so drop pre-modal holds.
                self.scroll_keys = KeyScrollState::default();
                self.mouse_pan.cancel_drag();
            }
            match self.match_menu.exit {
                Some(MenuExit::Program) => {
                    self.tally.exit_reason = "exit-program";
                    event_loop.exit();
                }
                Some(MenuExit::Match) => self.tally.exit_reason = "quit-match",
                None => {}
            }
            return;
        }
        // 对局窗口左键点选（E-0335 Q4 产品接线面，2026-12-18 消费落码）：
        // 按下→光标近选拾取→写选集（命中 select_only／空点 clear）→HUD
        // 选中态经既有 apply_world 链随帧重渲染。模态 F10 菜单/非在局相位
        // ＝不拾取（引擎 CGameUI 门链沿留）；拾取面=world_entry::pick。
        if matches!(
            &event,
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Left,
                state: winit::event::ElementState::Pressed,
                ..
            }
        ) {
            let in_game = self.driver.chain().session().phase().is_in_game();
            let modal = self.match_menu.view(&self.hud).is_some();
            if in_game && !modal {
                // 命令格命中优先（DOTA-CMDBAR3-W 沿留②接线·R532）：酒馆售
                // 钮点击消费购买订单，小地图消费按下，其余落世界拾取。
                if !self.hud_left_click() {
                    self.world_left_click();
                }
            }
        }
        // 地图捕获与镜头拖拽的输入分流（MOUSE-PAN-W / MINIMAP-RUNTIME-W）。
        match &event {
            WindowEvent::CursorMoved { .. } => {
                if self.minimap_input.is_captured() {
                    let in_game = self.driver.chain().session().phase().is_in_game();
                    let modal = self.match_menu.view(&self.hud).is_some();
                    if in_game && !modal {
                        if let Some((point, host)) = self.minimap_ctx_cursor() {
                            if let MinimapDrag::Move { target } =
                                self.minimap_input.drag(point, host)
                            {
                                let _ = self.minimap_apply_target(target);
                            }
                        }
                    } else {
                        self.minimap_cancel_capture("inactive");
                    }
                }
            }
            WindowEvent::CursorLeft { .. } => {
                self.minimap_cancel_capture("cursor-left");
            }
            WindowEvent::Focused(false) => {
                self.mouse_pan.on_focus(false);
                self.minimap_cancel_capture("focus-lost");
            }
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Middle,
                state,
                ..
            } => {
                self.mouse_pan
                    .on_middle_button(*state == winit::event::ElementState::Pressed);
            }
            WindowEvent::MouseInput {
                button: winit::event::MouseButton::Left,
                state: winit::event::ElementState::Released,
                ..
            } => {
                if self.minimap_input.release(BUTTON_LEFT) {
                    println!(
                        "MINIMAP-INPUT event=release button={BUTTON_LEFT} captured=0 (MINIMAP-RUNTIME-W R652)"
                    );
                }
            }
            _ => {}
        }
        // 键盘方向键滚动吸收（CAM-KEYSCROLL-EV R453 契约 1·写码窗 R454）：
        // 方向键四 VK→键状态镜像（按下/释放＝0x40060064/66 语义对应）；键码
        // 门→键盘臂→轴域三段单源在 camstate::key_scroll。方向键不入输入环
        // （非会话命令/页面事件域——vk_of 本就不映射＝既有边界一致）。
        if let WindowEvent::KeyboardInput { event: key, .. } = &event {
            if let winit::keyboard::PhysicalKey::Code(code) = key.physical_key {
                let vk = match code {
                    winit::keyboard::KeyCode::ArrowLeft => Some(0x25),
                    winit::keyboard::KeyCode::ArrowUp => Some(0x26),
                    winit::keyboard::KeyCode::ArrowRight => Some(0x27),
                    winit::keyboard::KeyCode::ArrowDown => Some(0x28),
                    _ => None,
                };
                if let Some(vk) = vk {
                    self.scroll_keys
                        .on_key(vk, key.state == winit::event::ElementState::Pressed);
                }
                // 命令按钮热键（DOTA-CMDBAR-INTERACT-W + CMD-CARD-W）：
                // 按下单 ASCII 字母数字→当前计划逐格热键（能力 `ahky`／
                // 销售 `Hotkey` 键或 Tip 色标——全本地语料，零硬编码）→
                // 销售格走购买链、能力格走订单链（`source=hotkey`）。在局
                // 且无模态菜单才触发。
                if key.state == winit::event::ElementState::Pressed && !key.repeat {
                    if let Some(ch) = keycode_char(code) {
                        let in_game = self.driver.chain().session().phase().is_in_game();
                        let modal = self.match_menu.view(&self.hud).is_some();
                        if in_game && !modal {
                            let hit = {
                                let Some(data) = self.cmd_data.as_ref() else {
                                    return;
                                };
                                let plan = &self.command_plan;
                                self.hud.selection_view().and_then(|view| {
                                    let entity = view.entity?;
                                    view.command_bindings.iter().enumerate().find_map(
                                        |(cell, &record)| {
                                            let record = record?;
                                            let ability_hotkey = plan
                                                .iter()
                                                .find(|(c, _)| *c == cell)
                                                .and_then(|(_, e)| e.hotkey());
                                            match ability_hotkey {
                                                Some(h) => ((h as char).to_ascii_lowercase()
                                                    == ch.to_ascii_lowercase())
                                                .then_some((cell, record, entity)),
                                                None => data
                                                    .hotkey_matches(&fourcc_id(record), ch)
                                                    .then_some((cell, record, entity)),
                                            }
                                        },
                                    )
                                })
                            };
                            if let Some((cell, record, entity)) = hit {
                                match self.command_plan.iter().find(|(c, _)| *c == cell) {
                                    Some((
                                        _,
                                        war3::game_hud::cmdbar_cards::CardCell::Ability(a),
                                    )) => {
                                        let (id, order_id, point_order) =
                                            (a.id, a.order_id, a.point_order);
                                        self.run_command_ability(
                                            cell,
                                            id,
                                            order_id,
                                            point_order,
                                            "hotkey",
                                        );
                                    }
                                    _ => self.run_command_purchase(cell, record, entity, "hotkey"),
                                }
                                return;
                            }
                        }
                    }
                }
            }
        }
        match event {
            WindowEvent::CloseRequested => {
                // 关闭请求已入采集环（WM_CLOSE 形态；退出决策在此）。
                self.tally.exit_reason = "window-close";
                event_loop.exit();
            }
            WindowEvent::Resized(size) => {
                if let Some(gfx) = self.gfx.as_mut() {
                    gfx.configure(size.width, size.height);
                    self.hud.resize_viewport(size.width, size.height);
                    if size.width != 0 && size.height != 0 {
                        gfx.window.request_redraw();
                    }
                }
            }
            WindowEvent::RedrawRequested => self.frame(event_loop),
            // 窗口移动补帧（WINDOW-MOVE-FPS-W）：标题栏拖动进入系统原生模态
            // 移动环（`WM_ENTERSIZEMOVE`）期间，`WM_PAINT` 派发被合并/节流
            // （本机实测从 ~54fps 掉到 ~23fps，帧间隔稳定 ~46ms），而每次移动
            // 的 `WM_WINDOWPOSCHANGED` 仍同步到达并映射为 `Moved`。在 `Moved`
            // 回调内直接渲染一帧，绕开被节流的 `WM_PAINT` 排队；帧内仍以
            // `request_redraw` 续链，稳态节拍不受影响。`frame` 内含重入闸。
            WindowEvent::Moved(_) => self.frame(event_loop),
            _ => {}
        }
    }

    /// 对局窗口左键点选（E-0335 Q4 产品接线面；拾取纯核＝
    /// `world_entry::pick` 单一源）：光标→当前相机帧投影→脚本单位近选→
    /// 写选集。命中＝`select_entity`（模型层簿记，引擎选择状态数组域
    /// E-0210 未决④沿守）；空点＝`clear_selection`（引擎空快照应用宿主
    /// `0x6f372a90` 的产品等价）。相机矩阵单源＝`game_camera::from_state`
    /// （与呈现同帧读面——事件时相机为上一帧值，引擎同用光标缓存域）。
    /// 光标＝最近 `CursorMoved` 客户域物理像素（可由同窗菜单相位交接，
    /// winit MouseInput 无坐标域）。逐次一行结构化记录（点击频度低，无
    /// 逐帧抑制需求）。
    fn world_left_click(&mut self) {
        // 待目标订单先消费（CMD-CARD-W：点单型能力武装后的世界左键＝取点
        // 下发，不落选集）。
        if self.consume_pending_order() {
            return;
        }
        let Some(size) = self.gfx.as_ref().map(|g| g.window.inner_size()) else {
            return;
        };
        let viewport = [size.width as f32, size.height as f32];
        if !(viewport[0] > 0.0 && viewport[1] > 0.0) {
            return;
        }
        let (cx, cy) = self.input.last_cursor();
        let cursor = [cx as f32, cy as f32];
        let Some(cam) = self.driver.chain().camera_state() else {
            return;
        };
        let frame = game_camera::from_state(cam, viewport[0], viewport[1]);
        let Some(cursor) = frame.local_cursor(cursor) else {
            return;
        };
        let pick = self.driver.chain().pick_script_unit_at(
            cursor,
            &frame.view_proj,
            frame.size(),
            war3::world_entry::PICK_RADIUS_PX,
        );
        let chain = self.driver.chain_mut();
        match pick {
            Some(entity) => {
                let ok = chain.select_entity(entity);
                println!(
                    "WORLD-SELECT result={} entity={} cursor=({cx},{cy}) (E-0335 Q4 产品接线)",
                    if ok { "selected" } else { "rejected" },
                    entity.get()
                );
            }
            None => {
                chain.clear_selection();
                println!("WORLD-SELECT result=cleared cursor=({cx},{cy}) (E-0335 Q4 产品接线)");
            }
        }
    }

    /// 命令格点击→购买订单（DOTA-CMDBAR3-W 沿留②接线·R532；purchase.rs
    /// 头注指名的「按钮动作入口」上游面）：光标→`command_button_at` 命中
    /// （winit 物理像素→ctx 空间＝`cursor_to_ctx_px` 同源先例 R344）→绑定
    /// 记录（可售单位 id＝购买订单 id 承载）→
    /// `WorldEntryChain::purchase_for_entity`（`execute_purchase` 产品包装；
    /// 单价＝图档 `Goldcost`/`Lumbercost` 读侧语料承载）。命中格＝消费
    /// （不落世界拾取）；小地图外零命中/零绑定/零实体＝false 落世界拾取。逐次一行
    /// 结构化记录（点击频度低，无逐帧抑制需求）。
    fn hud_left_click(&mut self) -> bool {
        let Some((point, host)) = self.minimap_ctx_cursor() else {
            return false;
        };
        // E-0333 小地图有独立按下链。缺少实时 M(+0x72c) 时也不拾取背后的单位。
        if self.cache.map_uv(&self.hud, point).is_some() {
            let outcome = self.minimap_input.press(BUTTON_LEFT, point, host);
            let (target_desc, result) = match outcome {
                MinimapPress::Captured { target } => {
                    let desc = minimap_target_desc(target);
                    (desc, self.minimap_apply_target(target))
                }
                MinimapPress::NotHit => ("target=none".to_string(), "not-hit"),
            };
            println!(
                "MINIMAP-INPUT event=press button={BUTTON_LEFT} captured={} matrix={} {target_desc} result={result} (MINIMAP-RUNTIME-W R652)",
                u8::from(self.minimap_input.is_captured()),
                if self.minimap_input.m_local().is_some() {
                    "present"
                } else {
                    "absent"
                },
            );
            return true;
        }
        // 捕获中重复按下（正常按住态不会出现）同样吞掉，避免穿透到命令格/世界拾取。
        if self.minimap_input.is_captured() {
            return true;
        }
        let Some(cell) = self.hud.command_button_at(point) else {
            return false;
        };
        let Some(view) = self.hud.selection_view() else {
            return false;
        };
        let Some(record) = view.command_bindings[cell] else {
            return false;
        };
        let Some(entity) = view.entity else {
            return false;
        };
        // 计划分发（CMD-CARD-W 2026-12-22）：销售格→既有购买链；能力格→
        // 订单链（点单型武装待目标态、立即型直发 Basic 订单）。
        match self.command_plan.iter().find(|(c, _)| *c == cell) {
            Some((_, war3::game_hud::cmdbar_cards::CardCell::Sell { .. })) => {
                self.run_command_purchase(cell, record, entity, "click");
            }
            Some((_, war3::game_hud::cmdbar_cards::CardCell::Ability(ability))) => {
                let (id, order_id, point_order) =
                    (ability.id, ability.order_id, ability.point_order);
                self.run_command_ability(cell, id, order_id, point_order, "click");
            }
            None => println!("CMD-CARD cell={cell} record={record} plan-miss (CMD-CARD-W)"),
        }
        true
    }

    /// 能力按钮共用执行（CMD-CARD-W 2026-12-22；点击/热键共用）：
    /// `order_id` 缺席（`aord` 无订单名或 `ORDER_TABLE` 未命中）＝零订单
    /// 如实；点单型＝武装待目标态（下一次世界左键取点下发），立即型＝
    /// `UnitOrder::Basic`（0x10；订单 id 域 [+0x1c]＝E-0335 命令对象布局
    /// 在档）直发。逐次一行结构化记录。
    fn run_command_ability(
        &mut self,
        cell: usize,
        id: u32,
        order_id: Option<u32>,
        point_order: Option<bool>,
        source: &str,
    ) {
        let Some(order_id) = order_id else {
            println!(
                "CMD-CARD cell={cell} id={} source={source} outcome=no-order (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes())
            );
            return;
        };
        let Some(point_order) = point_order else {
            println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=shape-unknown (CMD-CARD-W U-S7 沿留)",
                String::from_utf8_lossy(&id.to_be_bytes())
            );
            return;
        };
        if point_order {
            // 武装时选中实体随订单核符（换选即失效——消费侧比对）。
            let entity = self.hud.selection_view().and_then(|v| v.entity);
            self.pending_order = entity.map(|e| (order_id, e));
            println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=arm-target (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes())
            );
            return;
        }
        let order = war3::world_order::UnitOrder::Basic {
            a: 0,
            b: order_id,
            c: 0,
            d: 0,
        };
        let outcome = self
            .driver
            .chain_mut()
            .submit_unit_order(order, &SendGateReadings::OPEN);
        match outcome {
            Ok(r) => println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=issued seq={} (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes()),
                r.seq
            ),
            Err(e) => println!(
                "CMD-CARD cell={cell} id={} order={order_id:#x} source={source} outcome=reject reason={:?} (CMD-CARD-W)",
                String::from_utf8_lossy(&id.to_be_bytes()),
                e
            ),
        }
    }

    /// 待目标订单消费（CMD-CARD-W：点单型能力武装后的下一次世界左键）。
    /// 命中＝点单下发（世界点＝产品推导反投影——显式产品推导非引擎转录
    /// ，引擎 unproject 核 `FUN_6f3747f0`/frustum 通道沿留）并清除武装；
    /// 反投影缺席＝结构化不派发保留武装。
    fn consume_pending_order(&mut self) -> bool {
        let Some((order_id, armed_entity)) = self.pending_order else {
            return false;
        };
        // 换选核符：武装实体≠当前主选＝失效清除（换选沿）。
        match self.hud.selection_view().map(|v| v.entity) {
            Some(e) if e == Some(armed_entity) => {}
            _ => {
                self.pending_order = None;
                println!("CMD-CARD order={order_id:#x} outcome=disarm-reselect (CMD-CARD-W)");
                return false;
            }
        }
        let Some(size) = self.gfx.as_ref().map(|g| g.window.inner_size()) else {
            return false;
        };
        let viewport = [size.width as f32, size.height as f32];
        let (cx, cy) = self.input.last_cursor();
        let Some(cam) = self.driver.chain().camera_state() else {
            return false;
        };
        let frame = game_camera::from_state(cam, viewport[0], viewport[1]);
        let Some(cursor) = frame.local_cursor([cx as f32, cy as f32]) else {
            return true;
        };
        let z_plane = self
            .driver
            .chain()
            .camera_state()
            .and_then(|c| c.ground_z.as_ref())
            .map(|g| (g.0)(0.0, 0.0))
            .unwrap_or(0.0);
        let Some(inv) = game_camera::mat4_inverse(&frame.view_proj) else {
            println!("CMD-CARD order={order_id:#x} outcome=matrix-singular (CMD-CARD-W)");
            return true;
        };
        let Some(point) = war3::camstate::unproject_ground(&inv, frame.size(), cursor, z_plane)
        else {
            println!("CMD-CARD order={order_id:#x} outcome=unproject-miss (CMD-CARD-W)");
            return true;
        };
        let order = war3::world_order::UnitOrder::point_order(order_id, point[0], point[1]);
        let outcome = self
            .driver
            .chain_mut()
            .submit_unit_order(order, &SendGateReadings::OPEN);
        self.pending_order = None;
        match outcome {
            Ok(r) => println!(
                "CMD-CARD order={order_id:#x} target=({:.3},{:.3}) outcome=issued seq={} (CMD-CARD-W)",
                point[0], point[1], r.seq
            ),
            Err(e) => println!(
                "CMD-CARD order={order_id:#x} target=({:.3},{:.3}) outcome=reject reason={:?} (CMD-CARD-W)",
                point[0],
                point[1],
                e
            ),
        }
        true
    }

    /// 物理窗口光标→ctx 像素点＋ctx 宿主尺寸（与 `frame_run::map_rect` 同域）。
    fn minimap_ctx_cursor(&self) -> Option<([f32; 2], [f32; 2])> {
        let (cx, cy) = self.input.last_cursor();
        let size = self.gfx.as_ref()?.window.inner_size();
        let ctx = self.hud.asset_context();
        let host = [ctx.width as f32, ctx.height as f32];
        let point = war3::game_hud::first_frame::cursor_to_ctx_px(
            [cx, cy],
            [size.width, size.height],
            host,
        );
        Some((point, host))
    }

    /// 小地图目标消费：真世界点→`camera_pan_to`（PanCameraTo 产品面）；
    /// 缺席/退化＝结构化不派发。
    fn minimap_apply_target(&mut self, target: MinimapPanTarget) -> &'static str {
        match target {
            MinimapPanTarget::World([x, y]) => {
                if self.driver.chain_mut().camera_pan_to(x, y) {
                    "pan-queued"
                } else {
                    "pan-no-lane"
                }
            }
            MinimapPanTarget::MatrixAbsent => "matrix-absent",
            MinimapPanTarget::DegenerateBox => "degenerate-box",
        }
    }

    fn minimap_cancel_capture(&mut self, reason: &str) {
        if self.minimap_input.cancel_capture() {
            println!(
                "MINIMAP-INPUT event=cancel reason={reason} captured=0 (MINIMAP-RUNTIME-W R652)"
            );
        }
    }

    /// 命令购买共用执行（点击/热键）：资源门版购买订单（价格来自并入的
    /// `UnitBalance.slk` 列；金/木不足→vt+0x300 码 8/9 拒绝，零产出零扣款）。
    /// 成功扣款/产出/发射由 `execute_purchase` 完成；选择与命令卡在下一帧
    /// `apply_world`/`bind` 随世界快照刷新（引擎是否自动选中新英雄未证＝
    /// 不擅自改选集，未决项登记）。逐次一行结构化记录。
    fn run_command_purchase(
        &mut self,
        cell: usize,
        record: u32,
        entity: war3::world_entities::EntityId,
        source: &str,
    ) {
        match cmd_sale::submit(
            self.driver.chain_mut(),
            &self.command_plan,
            cell,
            record,
            entity,
        ) {
            Some(r) => println!(
                "CMDBAR-BUY cell={cell} record={record} source={source} outcome={:?} sold={} slot={:?} charged={:?} gate_code={} (DOTA-CMDBAR-INTERACT-W)",
                r.outcome, r.sold, r.slot, r.charged, r.gate_code
            ),
            None => println!(
                "CMDBAR-BUY cell={cell} record={record} source={source} outcome=unbound-or-no-lane (DOTA-CMDBAR-INTERACT-W)"
            ),
        }
    }
}

/// Mirror the client pointer (E-0174 D7) even when the menu captures window input.
fn collect_window_input(
    menu: &mut MatchMenu,
    hud: &HudRuntime,
    input: &mut WinitInputHost,
    mouse_pan: &mut MousePanState,
    event: &WindowEvent,
) -> bool {
    let consumed = menu.on_event(hud, event);
    if !consumed {
        input.on_window_event(event);
    }
    match event {
        WindowEvent::CursorMoved { position, .. } => {
            if consumed {
                input.set_cursor_position(position.x, position.y);
            }
            mouse_pan.on_cursor_moved(position.x as f32, position.y as f32);
        }
        WindowEvent::CursorLeft { .. } => mouse_pan.on_cursor_left(),
        _ => {}
    }
    consumed
}

fn minimap_target_desc(target: MinimapPanTarget) -> String {
    match target {
        MinimapPanTarget::World([x, y]) => format!("target=({x:.3},{y:.3})"),
        MinimapPanTarget::MatrixAbsent => "target=matrix-absent".to_string(),
        MinimapPanTarget::DegenerateBox => "target=degenerate-box".to_string(),
    }
}

/// 命令按钮 tooltip 悬停状态机（DOTA-CMDBAR-INTERACT-W + CMD-CARD-W）：
/// `point`＝ctx 空间光标（None/非在局/模态→清除）→`command_button_at`
/// 命中格→绑定记录（对象 id）→计划分发（能力格=`build_ability_tip_frame`
/// 能力 Profile 面；销售/缺计划格=`build_tip_frame` 单位面）→持有帧供本
/// 帧发射。悬停目标变化才重建并打印一行 `CMD-TIP state=show|absent|clear`
/// （离开/无命中/切选清除 `command_tip=None` 即离场不发射）。
pub(super) fn update_command_tooltip_state(
    hud: &HudRuntime,
    cmd_data: Option<&cmd_tooltip::CommandTipData>,
    plan: &[(usize, war3::game_hud::cmdbar_cards::CardCell)],
    hover: &mut Option<(usize, u32)>,
    tip_slot: &mut Option<cmd_tooltip::CommandTip>,
    point: Option<[f32; 2]>,
    active: bool,
) {
    let target = if active {
        point
            .and_then(|p| hud.command_button_at(p))
            .and_then(|cell| {
                let view = hud.selection_view()?;
                let record = view.command_bindings.get(cell).copied().flatten()?;
                Some((cell, record))
            })
    } else {
        None
    };
    if target == *hover {
        return;
    }
    let prev = *hover;
    *hover = target;
    match target {
        Some((cell, record)) => {
            let id = fourcc_id(record);
            let ability_cell = plan.iter().find(|(c, _)| *c == cell).is_some_and(|(_, e)| {
                matches!(e, war3::game_hud::cmdbar_cards::CardCell::Ability(_))
            });
            let built = cmd_data.and_then(|d| {
                if ability_cell {
                    cmd_tooltip::build_ability_tip_frame(d, &id)
                } else {
                    cmd_tooltip::build_tip_frame(d, &id)
                }
            });
            match built {
                Some(tip) => {
                    println!(
                        "CMD-TIP state=show cell={cell} record={record} id={} gold={} lumber={} food={} stock_max={:?} hotkey={} line1={} line2={} line3={} (DOTA-CMDBAR-INTERACT-W)",
                        tip.id,
                        tip.gold,
                        tip.lumber,
                        tip.food,
                        tip.stock_max,
                        tip.text
                            .hotkey
                            .map(|c| c.to_string())
                            .unwrap_or_else(|| "-".to_string()),
                        log_ascii(&tip.line1),
                        log_ascii(tip.line2.as_deref().unwrap_or("")),
                        log_ascii(tip.line3.as_deref().unwrap_or("")),
                    );
                    *tip_slot = Some(tip);
                }
                None => {
                    println!(
                        "CMD-TIP state=absent cell={cell} record={record} id={id} (DOTA-CMDBAR-INTERACT-W)"
                    );
                    *tip_slot = None;
                }
            }
        }
        None => {
            if let Some((cell, record)) = prev {
                println!(
                    "CMD-TIP state=clear cell={cell} record={record} (DOTA-CMDBAR-INTERACT-W)"
                );
            }
            *tip_slot = None;
        }
    }
}

/// 四字节对象 id（售表槽值＝大端 fourCC 整型）→ id 串（`Hmbr` 等）。
fn fourcc_id(record: u32) -> String {
    String::from_utf8_lossy(&record.to_be_bytes()).to_string()
}

/// 日志安全化：非 ASCII 图形/空格字符替换为 `?`（防控制字符换行）。
fn log_ascii(s: &str) -> String {
    s.chars()
        .map(|c| {
            if c.is_ascii_graphic() || c == ' ' {
                c
            } else {
                '?'
            }
        })
        .collect()
}

/// 物理键码→ASCII 字母数字（a-z / 0-9；大写由匹配侧忽略大小写）。
fn keycode_char(code: winit::keyboard::KeyCode) -> Option<char> {
    use winit::keyboard::KeyCode as Kc;
    Some(match code {
        Kc::KeyA => 'a',
        Kc::KeyB => 'b',
        Kc::KeyC => 'c',
        Kc::KeyD => 'd',
        Kc::KeyE => 'e',
        Kc::KeyF => 'f',
        Kc::KeyG => 'g',
        Kc::KeyH => 'h',
        Kc::KeyI => 'i',
        Kc::KeyJ => 'j',
        Kc::KeyK => 'k',
        Kc::KeyL => 'l',
        Kc::KeyM => 'm',
        Kc::KeyN => 'n',
        Kc::KeyO => 'o',
        Kc::KeyP => 'p',
        Kc::KeyQ => 'q',
        Kc::KeyR => 'r',
        Kc::KeyS => 's',
        Kc::KeyT => 't',
        Kc::KeyU => 'u',
        Kc::KeyV => 'v',
        Kc::KeyW => 'w',
        Kc::KeyX => 'x',
        Kc::KeyY => 'y',
        Kc::KeyZ => 'z',
        Kc::Digit0 => '0',
        Kc::Digit1 => '1',
        Kc::Digit2 => '2',
        Kc::Digit3 => '3',
        Kc::Digit4 => '4',
        Kc::Digit5 => '5',
        Kc::Digit6 => '6',
        Kc::Digit7 => '7',
        Kc::Digit8 => '8',
        Kc::Digit9 => '9',
        _ => return None,
    })
}

#[cfg(test)]
pub(crate) fn verify_modal_cursor_routing(hud: &HudRuntime) {
    use war3::game_input::source::NormalizedInput;
    use winit::dpi::PhysicalPosition;
    use winit::event::{DeviceId, ElementState, MouseButton};

    let mut menu = MatchMenu::default();
    let mut input = WinitInputHost::new();
    let mut mouse_pan = MousePanState::default();
    let device_id = DeviceId::dummy();
    let move_to = |[x, y]: [f32; 2]| WindowEvent::CursorMoved {
        device_id,
        position: PhysicalPosition::new(f64::from(x), f64::from(y)),
    };
    let click = |state| WindowEvent::MouseInput {
        device_id,
        state,
        button: MouseButton::Left,
    };
    let press = click(ElementState::Pressed);
    let release = click(ElementState::Released);
    let center =
        |[left, top, right, bottom]: [f32; 4]| [(left + right) / 2.0, (top + bottom) / 2.0];
    let mut route = |event: &WindowEvent| {
        collect_window_input(&mut menu, hud, &mut input, &mut mouse_pan, event)
    };
    let menu_button = center(hud.upper_button_bounds()[1].expect("Menu upper button"));
    assert!(!route(&move_to(menu_button)));
    assert!(route(&press));
    assert!(route(&release));

    let close_button = center(
        hud.esc_menu_buttons(1)
            .into_iter()
            .find(|button| button.code == 8)
            .expect("return to game button")
            .bounds,
    );
    assert!(route(&move_to(close_button)));
    assert!(route(&press));
    assert!(route(&release));
    assert!(!route(&press));
    assert!(!menu.is_modal());
    let [x, y] = close_button.map(|px| px as i32);
    let pending = input.pending();
    assert_eq!(pending.len(), 2, "one normal move and one post-modal click");
    assert_eq!(
        pending[1].normalized,
        NormalizedInput::MouseButton {
            mask: 1,
            pressed: true,
            x,
            y,
        },
        "the first click must use the position reached while the menu was open"
    );
    assert_eq!(input.last_cursor(), (x, y));
    assert_eq!(mouse_pan.cursor(), Some(close_button));

    let mut route = |event: &WindowEvent| {
        collect_window_input(&mut menu, hud, &mut input, &mut mouse_pan, event)
    };
    assert!(!route(&move_to(menu_button)));
    assert!(route(&press));
    assert!(route(&release));
    assert!(route(&WindowEvent::CursorLeft { device_id }));
    assert!(menu.is_modal());
    assert_eq!(input.pending_len(), 3, "modal leave must not enqueue input");
    assert_eq!(
        mouse_pan.cursor(),
        None,
        "modal leave must clear the camera mirror"
    );

    let reentry = [1.0, 200.0];
    assert!(collect_window_input(
        &mut menu,
        hud,
        &mut input,
        &mut mouse_pan,
        &move_to(reentry),
    ));
    assert_eq!(
        input.pending_len(),
        3,
        "modal reentry must not enqueue input"
    );
    assert_eq!(input.last_cursor(), (1, 200));
    assert_eq!(mouse_pan.cursor(), Some(reentry));
}
