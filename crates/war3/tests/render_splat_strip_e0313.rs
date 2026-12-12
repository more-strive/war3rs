//! E-0313 增补（FHRES-EV §B〔E13b〕×FHSTRIP-EV §B〔E13d〕×SPLAT-STRIP-EV2
//! §A–§H〔E13e/E13f/E13g〕×SPLAT-STRIP-EV3 §A–§H〔E13h/E13i/E13j＋E13k/E13l
//! 落 `fx_env::lightning` 注记面〕×SPLAT-STRIP-EV4 §A–§G〔E13m/E13q 落
//! `fx_env::lightning`＋E13n/E13o/E13p 落 `render/lightning_strip`〕
//! ×SPLAT-STRIP-EV5 §A–§H〔E13t/E13v 落 `fx_env::lightning`＋E13r/E13s/E13u/E13w
//! 落 `render/lightning_strip`〕×SPLAT-STRIP-EV7 §A–§G〔E13ad/E13ae/E13af/E13aj 落
//! `fx_env::lightning`＋E13ag/E13ah/E13ai 落 `render/lightning_strip`〕
//! ×SPLAT-STRIP-EV8 §A–§J〔E13ak–E13ar 落 `render/lightning_strip`＋
//! `fx_env::lightning`〕×SPLAT-STRIP-EV9 §A–§F〔E13as–E13av 落 `render/lightning_strip`
//! 注记级对齐〕×SPLAT-STRIP-EV10 §A–§F〔E13aw–E13ay 落 `render/lightning_strip`
//! 注记级对齐〕×SPLAT-STRIP-EV11 §A–§G〔登记面注记级对齐落 `render/lightning_strip`〕×SPLAT-STRIP-EV12 §A–§F〔登记面注记级对齐落 `render/lightning_strip`〕）**条带提交侧消费**验收套件（2026-12-10 SPLAT-STRIP-W 世界渲染线纯消费
//! 写码窗台账 w44 第 58 轮＋SPLAT-STRIP-W2 第 60 轮＋SPLAT-STRIP-W3 第 62 轮
//! ＋SPLAT-STRIP-W4 第 64 轮增补＋SPLAT-STRIP-W5 第 66 轮增补＋SPLAT-STRIP-W7 第 70 轮
//! 增补＋SPLAT-STRIP-W9 第 73 轮增补＋SPLAT-STRIP-W12 第 75 轮增补＋SPLAT-STRIP-W13 第 77 轮增补＋SPLAT-STRIP-W14 第 79 轮增补＋SPLAT-STRIP-W15 第 81 轮增补；零 REA job、零
//! War3.exe 启动/attach、零运行期探针、零视觉判读）。
//!
//! 权威面：`docs/evidence/e0313.md` 增补（FHRES-EV）§B＋增补（FHSTRIP-EV）§B
//! ＋增补（SPLAT-STRIP-EV2）§A–§H＋增补（SPLAT-STRIP-EV3）§A–§H＋增补
//! （SPLAT-STRIP-EV4）§A–§G＋增补（SPLAT-STRIP-EV5）§A–§H＋增补（SPLAT-STRIP-EV7）
//! §A–§G＋增补（SPLAT-STRIP-EV8）§A–§J＋增补（SPLAT-STRIP-EV9）§A–§F＋增补（SPLAT-STRIP-EV10）§A–§F＋增补（SPLAT-STRIP-EV11）§A–§G＋契约增量表
//! E13c–E13w＋E13ad–E13aj 行＋E13ak–E13ar 行＋E13as–E13av 行＋E13aw–E13ay 行＋EV11 §A–§G 登记面行＋EV12 §A–§F 登记面行＋E-0295 事实⑭/㉑（恒等行
//! 常量＋基 A/B wrapper 身份与四站恒等实参）。
//! 验收向量：
//! `evidence/summaries/e0313n-fhstrip-ev-static.txt`（71/71，sha256 `8b13b2c8…79a4d`）
//! ＋`evidence/summaries/e0313m-fhres-ev-static.txt`（102/102，sha256 `ff48de48…9480`）
//! ＋`evidence/summaries/e0313o-splatstrip-ev2-static.txt`（52/52，sha256
//! `40a0126a…54ace`）＋`evidence/summaries/e0313p-splatstrip-ev3-static.txt`
//! （70/70，sha256 `a1ad9e20…28e9a`）＋`evidence/summaries/e0313q-splatstrip-ev4-static.txt`
//! （108/108，sha256 `f2927562…b279`）＋`evidence/summaries/e0313r-splatstrip-ev5-static.txt`
//! （121/121，sha256 `cd8649bc…57ddf`）＋`evidence/summaries/e0313t-splatstrip-ev7-static.txt`
//! （211/211，sha256 `14e13b11…0a55bb`）＋`evidence/summaries/e0313u-splatstrip-ev8-static.txt`
//! （255/255，sha256 `61baba95…0952e8`）＋`evidence/summaries/e0313v-splatstrip-ev9-static.txt`
//! （37/37，sha256 `60c8c09a…dd00b`）＋`evidence/summaries/e0313w-splatstrip-ev10-static.txt`
//! （31/31，sha256 `4842a960…713f`）＋`evidence/summaries/e0313x-splatstrip-ev11-static.txt`
//! （20/20，sha256 `5034441c…3c0a`）＋`evidence/summaries/e0313y-splatstrip-ev12-static.txt`
//! （27/27，sha256 `07342350…ab7a`）。模型来源＝探针
//! `evidence/parsers/probe_e0313n_fhstrip_ev_static.py`＋`probe_e0313m_fhres_ev_static.py`
//! ＋`probe_e0313o_splatstrip_ev2_static.py`＋`probe_e0313p_splatstrip_ev3_static.py`
//! ＋`probe_e0313q_splatstrip_ev4_static.py`＋`probe_e0313r_splatstrip_ev5_static.py`
//! ＋`probe_e0313t_splatstrip_ev7_static.py`＋`probe_e0313u_splatstrip_ev8_static.py`
//! ＋`probe_e0313v_splatstrip_ev9_static.py`
//! ＋`probe_e0313w_splatstrip_ev10_static.py`＋`probe_e0313x_splatstrip_ev11_static.py`＋`probe_e0313y_splatstrip_ev12_static.py`；
//! 钉值机械引用／站序谱表机械转录；E13f/E13i/E13n/E13q 数学向量＝体转录逐指令序
//! 独立推演（python f32 每步舍入预推，期望值不取自本实现输出）；E13s callee 槽映射
//! 与零归一真值表＝python push 序×cdecl 机械预推（a11′=[ebp+0x38] 端点勘正候选
//! 归 EV5 归属窗）；E13ad 安装协议三参栈位＝push 序机械推导、E13ag 槽数＝
//! (末槽偏移÷4)+1 机械推导、E13ai 端点差与 245 反证＝窗界算术推导、E13aj 4CC＝
//! to_le_bytes 换字推导（期望值均不取自实现输出）；产品边界与缺席登记面见
//! `render/lightning_strip.rs` 头契约与任务记录
//! `.zcode/plans/render-splat-strip-w7-20261211.md`
//! （槽6 接收方类名/运行期未证四点/朝向语义/18 差异槽槽体内部/表尾异质/
//! 驱动宿主接线沿留不猜测）。

#![allow(dead_code)]

mod common;

use std::path::Path;

use common::sha256;
use war3::render::lightning_strip::{
    draw_submit_arg_zero_norm, matrix_point_xform, slot5_texture_phase_matrix,
    strip_quad_half_width, submit_strips, tex_divisor, translate_column_accum, GateFillBlock,
    IdentityArgForm, LightningStripEvent, StripCalleeKind, StripEndpointPair, StripIdentityBasis,
    StripSlotRole, ABSENT_FACES, ADDR_DEVICE_SINGLETON, ADDR_F32_0_0, ADDR_F32_0_5, ADDR_F32_1_0,
    ADDR_F32_255_0, ADDR_IDENT_ROW_CONST, ADDR_IDENT_SRC_END_BASE_A, ADDR_IDENT_SRC_END_BASE_B,
    ADDR_IDENT_SRC_START, ADDR_IDENT_SRC_THIRD, ADDR_NEG_ZERO_MASK, ADDR_POOL_LABEL_D3D,
    ADDR_POOL_LABEL_GL, ADDR_RTTI_NAME_D3D, ADDR_RTTI_NAME_GL, ADDR_RTTI_TD_BASE,
    ADDR_SQRT_GUARD_0_001, ADDR_STRIP_GATE, ADDR_SUBMIT_COUNTER_A, ADDR_SUBMIT_COUNTER_B,
    APPLY_CHANNEL_SEMANTICS, ASM_INDEXED_CALLER, DATA_RAW_TAIL_VA, DEPTH_POP_WRAPPER_CALLERS,
    DEPTH_PUSH_WRAPPER_CALLERS, DEVICE_CHANNEL_CACHE_OFF, DEVICE_FIELD_CACHE_TABLE,
    DEVICE_FIELD_CH_QUEUE, DEVICE_FIELD_CH_QUEUE_GRAIN, DEVICE_FIELD_COMMITTED_TABLE,
    DEVICE_FIELD_DEPTH_ARRAY, DEVICE_FIELD_DEPTH_CAP, DEVICE_FIELD_DEPTH_COUNT,
    DEVICE_FIELD_HWND_D3D, DEVICE_FIELD_HWND_GL, DEVICE_FIELD_TEX_STAGE, DEVICE_FIELD_UV_CHANGED,
    DEVICE_FIELD_UV_MIRROR, DEVICE_FIELD_UV_SNAPSHOT, DEVICE_FIELD_VAL_QUEUE,
    DEVICE_FIELD_VAL_QUEUE_GRAIN, DEVICE_MATRIX_BAND_BASE_OFF, DEVICE_MATRIX_BAND_STRIDE,
    DEVICE_VT_OP_SPECTRUM, DEVICE_VT_SLOTS, DEVICE_VT_SLOT_BODIES, DEVICE_VT_SLOT_RESOLVE,
    DRAW_SUBMIT_CALLEE_MAP, DRAW_SUBMIT_CALL_ARGS, DRAW_SUBMIT_ZERO_NORM_PAIRS,
    FLUSH_TRIGGER_STATIONS, FN_APPLY_D3D_MAT_FILL, FN_APPLY_D3D_STATE_HELPER,
    FN_ASM_INDEXED_CALLER_HOST, FN_ASSEMBLE_INDEXED, FN_ASSEMBLE_PAIR, FN_BAND_SAVE_BODY,
    FN_BASE_A_SAVE_BODY, FN_BASE_A_WRAPPER, FN_BASE_B_SAVE_BODY, FN_BASE_B_WRAPPER,
    FN_CHANNEL_CACHE_SET, FN_CONTAINER_PUSHBACK_BODY, FN_DEPTH_POP_WRAPPER, FN_DEPTH_PUSH_WRAPPER,
    FN_DEVICE_SINGLETON_INSTALLER, FN_DIRTY_PENDING_ENQUEUE, FN_DRAW_SUBMIT_BASE_BODY,
    FN_DRAW_SUBMIT_WRAPPER, FN_GETDC_CHAIN_BODY, FN_PENDING_FLUSH_BODY, FN_PERFRAME_ASSEMBLY_TAIL,
    FN_RESOLVER_SHELL, FN_SETTER_38_INDEXED, FN_SETTER_38_REC, FN_SETTER_ASL_18,
    FN_SHELL_THIN_WRAPPER, FN_SISTER_SHELL, FN_SQRT_IAT_THUNK, FN_STATE_POP_BODY, FN_STRIP_SHELL,
    FN_STRIP_SUBMIT_BODY, FN_THIRD_IDENTITY, FN_TRIPLE_OP_WRAPPER, FRONT_SEGMENT_STATIONS,
    GATE_FILL_BLOCKS, GATE_READ_STATION, GATE_VALUE_STATIONS, IDENTITY_BASIS_OPS, IDENT_ROW_CONST,
    LEAF_CALL_WIRING, LEAF_M_PUSH_STATIONS, LEAF_XFORM_CALL_STATIONS, OUT_BUF_OFFSETS,
    PURECALL_SLOTS, PURECALL_THUNK, RECORD_WRITEBACK_OFFSETS, REC_WIDTH_OFF, SHELL_CALL_STATION,
    SLOT3_ADDR, SLOT3_CENSUS_STATIONS, SLOT3_COPY_ROWS, SLOT4_ADDR, SLOT4_CENSUS_STATIONS,
    SLOT5_ADDR, SLOT5_CENSUS_STATIONS, SLOT5_IDENT_COPY_ROWS, SLOT_ROLES, SLOT_STATE_OPS,
    SQRT_CONTEXT_BEGIN, SQRT_CONTEXT_END, SQRT_IAT_SLOT, SQRT_IMPORT_TARGET, STRIP_BODY_CALLEES,
    STRIP_BODY_CC_BOUNDARY, STRIP_BODY_END, STRIP_BODY_STATIONS, STRIP_SHELL_END,
    STRIP_SQRT_STATION, ST_APPLY_CH0_EN_GATE, ST_APPLY_CH0_GL, ST_APPLY_CH1_GL,
    ST_APPLY_MAT_IMM_DOMAIN, ST_ASM_INDEXED_CB, ST_ASM_INDEXED_CTX, ST_ASM_INDEXED_FETCH,
    ST_ASM_PAIR_CB, ST_ASM_PAIR_CTX, ST_BASE_BODY_COUNTER_ADD, ST_BASE_BODY_RET_34,
    ST_CACHE_EQ_SKIP_GATE, ST_CALLBACK_CALL, ST_CALLBACK_END_BUF_PUSH, ST_CALLBACK_LOAD,
    ST_CALLBACK_NULL_SKIP, ST_CALLBACK_START_BUF_LEA, ST_CTX_LOAD, ST_D3D_CALL_BASE_BODY,
    ST_DEPTH_POP_CACHE_WRITEBACK, ST_DEPTH_POP_DEC, ST_DEPTH_POP_DEPTH_READ,
    ST_DEPTH_POP_DIRTY_RESET, ST_DEPTH_POP_GRAIN_ALIGN, ST_DEPTH_POP_TOP_READ,
    ST_DEPTH_POP_VALQUEUE_BASE, ST_DEPTH_PUSH_INC, ST_DEPTH_PUSH_MARK_LOAD,
    ST_DEPTH_STACK_CONTAINER_LEA, ST_DEVICE_CTOR_D3D_CALL, ST_DEVICE_CTOR_GL_CALL,
    ST_DEVICE_SINGLETON_INSTALL, ST_DIRTY_SET, ST_DISPATCH_VT64, ST_DISPATCH_VT68,
    ST_DISPATCH_VT78_TAILJMP, ST_DISPATCH_VT98, ST_DRAW_CALL_SITE, ST_ENQUEUE_CACHE_ENTRY_WRITE,
    ST_ENQUEUE_DEPTH_DEDUP_GATE, ST_ENQUEUE_DEPTH_READ, ST_ENQUEUE_DIRTY_GATE,
    ST_ENQUEUE_DIRTY_SET, ST_ENQUEUE_VALQUEUE_DEPTH_WRITE, ST_ENQUEUE_VALUE_PUSH,
    ST_FLUSH_APPLY_CALL, ST_FLUSH_CLEAR_DIRTY, ST_FLUSH_COMMIT_WRITEBACK, ST_FLUSH_DRAIN_RESET,
    ST_GATE_READ, ST_GETDC_ARG_PUSH, ST_GETDC_CALL, ST_GL_CALL_BASE_BODY, ST_LEAF_GENPT_LOAD,
    ST_LEAF_TRANSLATE_CALL, ST_LEAF_TRANSLATE_M_SLOT5, ST_MAPWINDOWPOINTS_CALL,
    ST_MAZE_TAIL_BASE_A_LOAD, ST_SLOT3_M_PUSH, ST_SURFACE_GATE_COMISS, ST_SURFACE_GATE_SETA,
    ST_TEX_DIVISOR_JP, ST_TEX_DIVISOR_LAHF, ST_TEX_DIVISOR_SUBST_1, ST_TEX_DIVISOR_TEST44,
    ST_TEX_DIVISOR_UCOMISS, ST_TEX_PHASE_DIV, ST_TEX_PHASE_LOAD, ST_TEX_PHASE_NEG,
    ST_TEX_PHASE_STORE, ST_TEX_V_CLEAR_PAD, ST_TEX_V_CLEAR_Z, ST_WRAPPER_COUNTER_INC,
    ST_WRAPPER_RET_2C, ST_WRITEBACK_END_XY, ST_WRITEBACK_END_Z, ST_WRITEBACK_START_XY,
    ST_WRITEBACK_START_Z, ST_Z_BUFFER_LOAD_END, ST_Z_BUFFER_LOAD_START, TAIL_JUMP_STATION,
    TAIL_OP_SEQUENCE, TEX_TRANSLATE_V_BUF, THIN_WRAPPER_HEAD_BYTES, VT_CGXDEVICE_BASE,
    VT_CGXDEVICE_D3D, VT_CGXDEVICE_OPENGL,
};
// EV6（E13x/E13aa/E13ab）消费锚
use war3::render::lightning_strip::{
    ADDR_F32_0_005, ADDR_F32_100_0, ADDR_F32_1_3, ADDR_FPS_FORMAT_STRING, ADDR_FPS_THROTTLE_GATE,
    ADDR_FRAME_TIME_RING_HEAD, ADDR_FRAME_TIME_RING_ITEMS, ADDR_MAIN_WINDOW_FLAG,
    ADDR_MEM_FORMAT_STRING, ADDR_PATROL_FRAME_COUNT_ACC, ADDR_PATROL_LAST_FRAME_COUNT,
    ADDR_TICK_BASE_TABLE, ADDR_TICK_DIVISOR_TABLE, DEVICE_FIELD_TICK_PAIR_A,
    DEVICE_FIELD_TICK_PAIR_B, FN_DRAW_SUBMIT_SECOND_ACC, FN_FPS_FORMAT, FN_FRAME_SCHEDULER_BODY,
    FN_FRAME_STAT_GETTER, FN_FRAME_STAT_GETTER_THUNK, FN_FRAME_STAT_ROLL, FN_FRAME_TIME_QUERY,
    FN_MAIN_WINDOW_CREATE_BODY, FN_TICK_DELTA_ACCUM, FN_TICK_NORM_HELPER, FN_TICK_PAIR_STORE,
    FPS_FORMAT_CAPACITY, FPS_TEXT_FIELD_OFF, FPS_THROTTLE_LONG_MS, FPS_THROTTLE_SHORT_MS,
    FRAME_STAT_GETTER_CALLERS, FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT, FRAME_STAT_SNAPSHOT_WINDOW,
    GL_SLOT13_BODY_BEGIN, GL_SLOT13_BODY_END, GL_SLOT13_BODY_LEN, PATROL_GATE_THRESHOLD,
    STRIP_TAIL_BEGIN, STRIP_TAIL_END, ST_BASE_BODY_SECOND_ACC_ADD, ST_DEVICE_HWND_WRITE,
    ST_FPS_THROTTLE_BRANCH_250MS, ST_FPS_THROTTLE_WRITE, ST_FRAME_SCHED_CENTISEC,
    ST_FRAME_SCHED_FRAME_COUNT_INC, ST_FRAME_SCHED_GEOM_ACC, ST_FRAME_SCHED_GEOM_READBACK,
    ST_FRAME_SCHED_GEOM_RESET, ST_FRAME_SCHED_GEOM_WRITEBACK, ST_FRAME_SCHED_TIME_TRUNC,
    ST_FRAME_STAT_ROLL_CALL, ST_GETTER_THUNK_CALL, ST_GL_SLOT13_RET4, ST_MAIN_WINDOW_CREATE_CALL,
    ST_MAIN_WINDOW_FLAG_SET, ST_PATROL_FRAME_DEDUP_CMP, ST_PATROL_GATE_15000,
    ST_TAIL_FOLD_CURSOR_COPY, ST_TAIL_FOLD_CURSOR_COPY_END, ST_TAIL_LOOP_BACK_TARGET,
    TAIL_CURSOR_STRIDE, TAIL_STATION_ROLES, TICK_BASE_TABLE, TICK_DIVISOR_TABLE,
};
// EV7（E13ag/E13ah/E13ai）消费锚
use war3::render::lightning_strip::{
    ADDR_GL_SLOT13_ENTRY, ADDR_GL_VT_SLOT3_ENTRY, CM_DRAIN_EXTRA_SLOT_TARGET, FAMILY_S7_TYPE_ID,
    FAMILY_VT_SHARED_SLOTS, FAMILY_VT_SLOT38_SHARED_PRED, FAMILY_VT_TABLE_ROWS,
    FAMILY_VT_TAIL_FIRST_DWORD, FAMILY_VT_VARYING_SLOT_OFFSETS, FN_BASE_VT_SLOT3_BODY,
    FN_D3D_VT_SLOT3_BODY, GL_SLOT3_BODY_BEGIN, GL_SLOT3_BODY_END, GL_SLOT3_BODY_LEN,
    GL_VT_SLOT3_TARGET, STRIP_TAIL_INSN_COUNT, STRIP_TAIL_LEN_BYTES, ST_D3D_SLOT3_HWND_WRITE,
    ST_GL_SLOT3_BASE_CALL, ST_GL_SLOT3_FAILPATH_RET, ST_GL_SLOT3_RET, ST_TAIL_EXIT_LOAD_60,
    ST_TAIL_HALF_CONST_LOAD, ST_TAIL_LOOP_GATE, ST_TAIL_MINUS_MOV, ST_TAIL_MINUS_MOVQ,
    ST_TAIL_PLUS_MOV, ST_TAIL_PLUS_MOVQ,
};
// EV8（E13an/E13ao/E13ap/E13aq）消费锚
use war3::world_runtime::fx_env::lightning::{
    LightningDataRow, LightningManager, ADDR_CLIGHTNING_ROW_TABLE, ADDR_DOUBLE_CORRECTION_TABLE,
    ADDR_F32_2_0, ADDR_MIX_CONST_BUF_025, ADDR_MIX_CONST_REC_075, ADDR_NOISE_CONTAINER,
    ADDR_NOISE_CONTAINER_BUF, ADDR_NOISE_LAZY_GATE, ADDR_SEGMENT_RNG_SLOT, ADDR_TD_C3VECTOR_NAME,
    ADDR_WIDGET_DAMAGE_DATA_NAME, FN_ADD_LIGHTNING_EX_LAYER, FN_CB_ENDPOINT_HELPER_A,
    FN_CB_ENDPOINT_HELPER_B, FN_CB_HANDLE_RESOLVE, FN_COLOR_GETTER_INDEXED, FN_COLOR_GETTER_REC,
    FN_COLOR_SETTER_INDEXED, FN_COLOR_SETTER_REC, FN_NOISE_ATEXIT_RELEASER, FN_NOISE_RESIZE,
    FN_NOISE_RNG_NEXT, FN_STRIP_CALLBACK_B, FN_STRIP_CALLBACK_C, FN_STRIP_CALLBACK_MAIN,
    FN_TRUNC_HELPER, FN_WIDTH_SETTER_DEAD, FN_WIDTH_SHELL, MIX_RING_BEGIN, MIX_RING_END,
    RESOLVER_HOST_DAMAGE_DOMAIN, RESOLVER_HOST_TABLE, STRIP_CALLBACK_TARGET_NULL,
    STRIP_CALLBACK_TARGET_STATIONS, ST_NOISE_CONTAINER_ZERO, ST_ROW_WIDTH_LOAD,
    ST_SHELL_WIDTH_LOAD, ST_STRIP_COLOR_ALPHA_BYTE, ST_STRIP_COLOR_FULL, ST_WIDTH_LOAD_CREATE,
    ST_WIDTH_WRITE_CREATE, ST_WIDTH_WRITE_DEAD_BODY, WIDTH_READ_STATIONS,
    WIDTH_SETTER_FAMILY_WIRING,
};
use war3::world_runtime::fx_env::lightning::{
    FAMILY_LIFECYCLE_NOTES, FAMILY_MIRROR_NOTES, FAMILY_OBJECT_DOMAIN_NOTES,
};
// EV6（E13y/E13z/E13ac）消费锚
use war3::world_runtime::fx_env::lightning::{
    ADDR_CA_AGENT_BASE_RTTI_NAME, CA_FIELD_UNIT_PTR, CB_CTX_ENDPOINT_DISPATCH_SLOT,
    CUNIT_VT_SLOT_SPECTRUM, FN_CB_UNIT_VALIDITY_GATE, FN_INSTALL_SLOT_SHARED_PRED,
    FN_UNIT_POSITION_PROVIDER, FN_UNIT_TYPE_SIGNATURE_GETTER, PANEL_INSTALL_OFFSETS,
    RESOLVER_HOST_FAMILIES, RTTI_CAGENTBASEABS_COL, RTTI_CAGENTBASEABS_VFTABLE, RTTI_CUNIT_COL,
    RTTI_CUNIT_TD, RTTI_CUNIT_VFTABLE, STRIP_CALLBACK_BODY_BOUNDS, ST_CA_TOR2_TAG_WRITE,
    ST_CA_TOR_TAG_AGENT, ST_CA_TOR_TAG_AGENT_ALT, ST_CA_TOR_VFTABLE_WRITE, ST_CB_AGENT_TO_UNIT,
    ST_CB_CTX_ENDPOINT_DISPATCH, ST_UNIT_FLAG_GATE, ST_WIDTH_DEFAULT_BRANCH,
    ST_WIDTH_DEFAULT_GATE_JNE, ST_WIDTH_DEFAULT_GATE_TEST, TAG_CLASS_AGENT_BASE,
    TAG_CLASS_AGENT_BASE_ALT, TAG_UNIT_TYPE_SIGNATURE, UNIT_POSITION_MEMBER_OFF,
    WIDTH_READ_STATION_ROLES,
};
// EV7（E13ad/E13ae/E13af/E13aj）消费锚
use war3::world_runtime::fx_env::lightning::{
    ADDR_CB_FASTPATH_G1, ADDR_CB_FASTPATH_G2, ADDR_CB_WORLD_OFFSET_XYZ, ADDR_TLS_MANAGER_SINGLETON,
    CA_SLOT12_OFFSET, CA_SLOT6_FORWARD_OFFSET, CA_SLOT8_OFFSET, CA_UNIT_PTR_E8_WRITERS,
    CB_FASTPATH_STATIONS, CB_FASTPATH_UNPROVEN_NOTES, FN_CA_BASE_CTOR, FN_CA_SLOT12_THUNK_BODY,
    FN_CA_SLOT12_THUNK_JMP, FN_CA_SLOT8_FORWARDER, FN_CA_UNIT_PTR_SETTER, FN_CB_ATTACH_BODY,
    FN_CB_ATTACH_DEFAULT_BODY, FN_CB_MATRIX_COL_ASSEMBLE, FN_CB_SOFTADD, FN_CB_TIMEBASE_BODY,
    FN_CB_TIMEBASE_CALL_A, FN_CB_TIMEBASE_CALL_B, FN_CB_XFORM1_BODY, FN_CB_XFORM1_NEGATE,
    FN_CB_XFORM1_QUAT, FN_CB_XFORM2_BODY, FN_FLAG54_OR2_DIRECT, FN_FLAG54_OR2_TABLE,
    FN_INSTALL_SLOT_BODY, FN_MANAGER_LAZY_CTOR, FN_SHARED_PRED_SETTLE, FN_TLS_SINGLETON_CONST,
    SHARED_PRED_DWORD_REFS, SHARED_PRED_STATIONS, SISTER_SHELL_E8_CALLERS, ST_ASM200_CTX_LOAD,
    ST_CA_CTOR_ZERO_54, ST_CA_F8_FORWARD_CALL, ST_CA_F8_KEY_READ, ST_CA_F8_PTR_READ,
    ST_CA_SLOT12_LOOKUP, ST_CA_SLOT12_SETTER_CALL, ST_CA_SLOT12_TAG_READ,
    ST_CA_UNIT_PTR_INC_REFCNT, ST_CA_UNIT_PTR_SET, ST_CA_UNIT_PTR_TEST, ST_CA_UNIT_PTR_ZERO_WRITE,
    ST_CB_AP_CALL, ST_CB_AP_ZERO, ST_CB_AT_B8, ST_CB_AT_DEFAULT_CALL, ST_CB_AT_FLAG_TEST,
    ST_CB_AT_FSTP_Z, ST_CB_AT_SPEED_CALL, ST_CB_AT_SPEED_READ, ST_CB_BD_ROW1, ST_CB_BD_ROW2,
    ST_CB_TQ_230, ST_CB_TQ_234, ST_CB_TQ_238, ST_CB_TQ_23C, ST_CB_TQ_XOR_SIGN, ST_CB_XF1_BRANCH,
    ST_CB_XF1_JNE, ST_CB_XF1_NEG_CALL, ST_CB_XF1_QUAT_CALL, ST_COLOR_SETTER_INDEXED_WRITE,
    ST_FLAG54_AND, ST_FLAG54_AND2_TABLED, ST_FLAG54_OR, ST_FLAG54_OR2_TABLED,
    ST_INSTALL_BODY_ASM_CALL, ST_INSTALL_BODY_GETTER_CALL, ST_INSTALL_BODY_MOVECX,
    ST_INSTALL_BODY_PUSH_CTX, ST_INSTALL_BODY_PUSH_ECX, ST_INSTALL_BODY_PUSH_EDX,
    ST_INSTALL_BODY_RET, TAG_CLASS_AGENT_BASE_ALT_BYTES, TAG_CLASS_AGENT_BASE_BYTES,
    TAG_UNIT_TYPE_SIGNATURE_BYTES, U3W4_IMM_STATIONS, VT_CRLAGENT_BASE, VT_CROPE_BASE,
};

fn repo_root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn load_summary_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(&repo_root()).join(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    String::from_utf8(lf).expect("summary utf8")
}

fn summary_sha256_lf(path: &str) -> String {
    let bytes = std::fs::read(Path::new(&repo_root()).join(path)).expect("read summary");
    let lf: Vec<u8> = bytes.into_iter().filter(|&b| b != b'\r').collect();
    let h = sha256(&lf);
    h.iter().map(|b| format!("{b:02x}")).collect()
}

fn line_with<'a>(s: &'a str, needle: &str) -> &'a str {
    s.lines()
        .find(|l| l.contains(needle))
        .unwrap_or_else(|| panic!("line not found: {needle}"))
}

/// 摘要节切片（`[start, end)`；end 缺席取尾）。
fn section<'a>(s: &'a str, start: &str, end: &str) -> &'a str {
    let from = s
        .find(start)
        .unwrap_or_else(|| panic!("section start: {start}"));
    let rest = &s[from..];
    match rest.find(end) {
        Some(to) => &rest[..to],
        None => rest,
    }
}

/// 摘要 `(1, 2, 1, 3)` 形元组 → `Vec<u32>`（括号内逗号分隔，逐项解析失败即红）。
fn parse_paren1_tuple(s: &str) -> Vec<u32> {
    let inner = s.split_once('(').expect("open paren").1;
    let inner = inner.split_once(')').expect("close paren").0;
    inner
        .split(',')
        .map(|x| x.trim().parse::<u32>().expect("tuple item"))
        .collect()
}

/// 十六进制字节串 → u32（小端装载，串长 ≤8 hex 字符＝≤4B）。
fn le_u32(hexstr: &str) -> u32 {
    assert!(
        hexstr.len() % 2 == 0 && hexstr.len() <= 8,
        "hex len: {hexstr}"
    );
    let mut b = [0u8; 4];
    for i in 0..hexstr.len() / 2 {
        b[i] = u8::from_str_radix(&hexstr[i * 2..i * 2 + 2], 16).expect("hex byte");
    }
    u32::from_le_bytes(b)
}

const SUM_N: &str = "evidence/summaries/e0313n-fhstrip-ev-static.txt";
const SUM_M: &str = "evidence/summaries/e0313m-fhres-ev-static.txt";
const SUM_O: &str = "evidence/summaries/e0313o-splatstrip-ev2-static.txt";
const SUM_P: &str = "evidence/summaries/e0313p-splatstrip-ev3-static.txt";
const SUM_Q: &str = "evidence/summaries/e0313q-splatstrip-ev4-static.txt";
const SUM_R: &str = "evidence/summaries/e0313r-splatstrip-ev5-static.txt";
const SUM_S: &str = "evidence/summaries/e0313s-splatstrip-ev6-static.txt";
const SUM_T: &str = "evidence/summaries/e0313t-splatstrip-ev7-static.txt";
const SUM_U: &str = "evidence/summaries/e0313u-splatstrip-ev8-static.txt";
const SUM_V: &str = "evidence/summaries/e0313v-splatstrip-ev9-static.txt";
const SUM_W: &str = "evidence/summaries/e0313w-splatstrip-ev10-static.txt";
const SUM_X: &str = "evidence/summaries/e0313x-splatstrip-ev11-static.txt";
const SUM_Y: &str = "evidence/summaries/e0313y-splatstrip-ev12-static.txt";
const DOC_E0313: &str = "docs/evidence/e0313.md";

// ── §0 摘要身份与检查计数 ──

#[test]
fn summary_identity_and_pass_counts() {
    assert_eq!(
        summary_sha256_lf(SUM_N),
        "8b13b2c8bfe58b57d7100426e30b670686114b819221de13121be6e6ae779a4d",
        "e0313n 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let n = load_summary_lf(SUM_N);
    assert!(n.contains("PASS 71/71"), "e0313n 检查计数");
    assert!(
        n.contains(
            "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a OK"
        ),
        "e0313n 目标身份"
    );
    let m = load_summary_lf(SUM_M);
    assert!(m.contains("PASS 102/102"), "e0313m 检查计数");
    assert_eq!(
        summary_sha256_lf(SUM_M).split_at(8).0,
        "ff48de48",
        "e0313m 摘要 sha256 前缀＝登记双跑同哈希（FFRES-EV §B 结构钉来源）"
    );
    // E13e/E13f/E13g 权威摘要（SPLAT-STRIP-EV2）
    assert_eq!(
        summary_sha256_lf(SUM_O),
        "40a0126a86abfb61291136930ed396154d1751ec7648253543d784d4fff54ace",
        "e0313o 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let o = load_summary_lf(SUM_O);
    assert!(o.contains("PASS 52/52"), "e0313o 检查计数");
    assert!(
        o.contains(
            "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a OK"
        ),
        "e0313o 目标身份"
    );
    // REA job 原始输出登记（EV2 首部行）
    let head = line_with(
        &o,
        "REA job 读数 spool/out-20261210123147-vtxleaf-pvpk.json",
    );
    assert!(
        head.contains("ev_3a23c002"),
        "叶体 asm 通道 evidence_id: {head}"
    );
    // E13h–E13l 权威摘要（SPLAT-STRIP-EV3）
    assert_eq!(
        summary_sha256_lf(SUM_P),
        "a1ad9e20a67c9a18a50d024e8fee7f125c3d498c53b5923dca44432df5728e9a",
        "e0313p 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let p = load_summary_lf(SUM_P);
    assert!(p.contains("PASS 70/70"), "e0313p 检查计数");
    assert!(
        p.contains(
            "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a OK"
        ),
        "e0313p 目标身份"
    );
    assert!(
        p.contains("sqrt IAT [0x6f94e424] = MSVCR120.dll!_libm_sse2_sqrt_precise"),
        "e0313p sqrt IAT 钉"
    );
    // E13m–E13q 权威摘要（SPLAT-STRIP-EV4）
    assert_eq!(
        summary_sha256_lf(SUM_Q),
        "f2927562dd2e73a2996ae5c02a4898f93ddf53a98c399bd2673b11f723ab8279",
        "e0313q 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let q = load_summary_lf(SUM_Q);
    assert!(q.contains("PASS 108/108"), "e0313q 检查计数");
    assert!(
        q.contains(
            "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a OK"
        ),
        "e0313q 目标身份"
    );
    let probe = line_with(&q, "探针 sha256 b004516a");
    assert!(
        probe.contains("3c01"),
        "探针身份行尾段（b004516a…3c01）: {probe}"
    );
    let raw = line_with(&q, "REA 交叉通道 raw");
    assert!(
        raw.contains("bc5c050d") && raw.contains("ev_33e41603") && raw.contains("16/16 ok"),
        "REA raw/evidence_id/batch 计数: {raw}"
    );
    // 体界 CC 边界（EV3 §A：全部值站闭包 [0x6f87a9d0, 0x6f87b0fa)）
    let pdoc = load_summary_lf(DOC_E0313);
    assert!(
        pdoc.contains(
            "全部值站闭包＝条带体 [0x6f87a9d0, 0x6f87b0fa)（体界 CC 边界本窗钉 0x6f87b0fa）"
        ),
        "EV3 体界 CC 边界钉"
    );
    assert_eq!(STRIP_BODY_CC_BOUNDARY, 0x6f87_b0fa, "CC 边界常量");
    assert_eq!(STRIP_BODY_END, 0x6f87_b0f9, "体界 ret 站常量对合");
    // E13r–E13w 权威摘要（SPLAT-STRIP-EV5；零 REA job＝全部定谳面字节级可证）
    assert_eq!(
        summary_sha256_lf(SUM_R),
        "cd8649bca9618e44f742884eff18df0e8f134735682bce224d528e7241057ddf",
        "e0313r 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let r = load_summary_lf(SUM_R);
    assert!(r.contains("PASS 121/121"), "e0313r 检查计数");
    assert!(
        r.contains(
            "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a OK"
        ),
        "e0313r 目标身份"
    );
    let probe_r = line_with(&r, "探针 sha256 0ed6656b");
    assert!(
        probe_r.contains("33195"),
        "探针身份行尾段（0ed6656b…33195）: {probe_r}"
    );
    // E13x–E13ac 权威摘要（SPLAT-STRIP-EV6；零 REA job＝全部定谳面字节级可证）
    assert_eq!(
        summary_sha256_lf(SUM_S),
        "4cf92ee766350d8bff2b4d11b485c4704eb25c723e7bac7c929d9f54d99234f7",
        "e0313s 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let s = load_summary_lf(SUM_S);
    assert!(s.contains("PASS 229/229"), "e0313s 检查计数");
    // EV6 摘要身份为「sha256 行＋expected 对照行」双行式（EV5 单行带 OK 不同构）
    let s_id = line_with(&s, "Game.dll sha256 = e04d");
    assert!(
        s_id.trim_end()
            .ends_with("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"),
        "e0313s 目标身份 sha256 行: {s_id}"
    );
    let s_exp = line_with(&s, "expected");
    assert!(
        s_exp.trim_end().ends_with("OK"),
        "e0313s 目标身份对照行（expected＝sha256 ⇒ OK）: {s_exp}"
    );
    let s_head = line_with(&s, "§0 目标身份");
    assert!(s_head.contains("§0"), "e0313s 首节锚: {s_head}");
    // E13ad–E13aj 权威摘要（SPLAT-STRIP-EV7；零 REA job＝全部定谳面字节级可证）
    assert_eq!(
        summary_sha256_lf(SUM_T),
        "14e13b117317afa740eae8d2ad7d12c4c5cb9677c481d6f36e48acc40f0a55bb",
        "e0313t 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    let t = load_summary_lf(SUM_T);
    assert!(t.contains("PASS 211/211"), "e0313t 检查计数");
    // EV7 摘要身份为「sha256 行＋expected 对照行」双行式（同 EV6/EV5 同构）
    let t_id = line_with(&t, "Game.dll sha256 = e04d");
    assert!(
        t_id.trim_end()
            .ends_with("e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"),
        "e0313t 目标身份 sha256 行: {t_id}"
    );
    let t_exp = line_with(&t, "expected");
    assert!(
        t_exp.trim_end().ends_with("OK"),
        "e0313t 目标身份对照行（expected＝sha256 ⇒ OK）: {t_exp}"
    );
    // 探针身份行（EV7 登记 sha256 e4a79bf0…ade6）
    let t_probe = line_with(&t, "探针 probe_e0313t_splatstrip_ev7_static.py");
    assert!(
        t_probe.contains("零桥 capstone＋活档直读"),
        "e0313t 探针通道句: {t_probe}"
    );
    assert!(
        load_summary_lf(DOC_E0313).contains(
            "probe_e0313t_splatstrip_ev7_static.py`（sha256 `e4a79bf01dbd44ae709f35839840b7cbc6e90efce63af5f3fe96f749d046ade6`"
        ),
        "详情档探针 sha256 钉"
    );
}

// ── §1.1/§1.3 驱动链钉（E9 尾跳勘正锚＋薄包装字节钉） ──

#[test]
fn driver_chain_pins() {
    let n = load_summary_lf(SUM_N);
    // E9 尾跳站（§1.1：0x6f87b100 条带壳: 0x6f766817/E9）
    let line = line_with(&n, "0x6f87b100 条带壳:");
    assert!(
        line.contains("0x6f766817/E9"),
        "E9 尾跳站＝E8-only 普查盲区勘正锚: {line}"
    );
    let line = line_with(&n, "0x6f87a9d0 条带体:");
    assert!(
        line.contains("0x6f87b120/E8"),
        "体 E8 caller 恰一站: {line}"
    );
    assert_eq!(TAIL_JUMP_STATION, 0x6f76_6817, "尾跳站常量");
    assert_eq!(FN_STRIP_SHELL, 0x6f87_b100, "壳常量");
    assert_eq!(FN_STRIP_SUBMIT_BODY, 0x6f87_a9d0, "体常量");
    assert_eq!(SHELL_CALL_STATION, 0x6f87_b120, "壳逐记录调用站");
    // 薄包装字节钉（§1.3a [pin]）
    let pin = line_with(&n, "[pin] 0x6f766810 = ");
    assert!(
        pin.contains("e84bffffff8bc8e9e4481100"),
        "薄包装头字节钉: {pin}"
    );
    assert_eq!(FN_SHELL_THIN_WRAPPER, 0x6f76_6810, "薄包装常量");
    assert_eq!(
        THIN_WRAPPER_HEAD_BYTES,
        [0xe8, 0x4b, 0xff, 0xff, 0xff, 0x8b, 0xc8, 0xe9, 0xe4, 0x48, 0x11, 0x00],
        "call FUN_6f766760; mov ecx,eax; jmp FUN_6f87b100（§1.3a 全体 12 B）"
    );
}

// ── §2.1 有序 25 站机械转录 ──

/// 从摘要 §2.1 机械解析有序站对（`    0x… call 0x…` 形）。
fn parse_ordered_stations(n: &str) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    let mut in_block = false;
    for l in n.lines() {
        if l.contains("2.1 有序直接 call 序列") {
            in_block = true;
            continue;
        }
        if in_block {
            let t = l.trim();
            if t.starts_with("0x") && t.contains(" call 0x") {
                let mut it = t.split_whitespace();
                let station = it.next().unwrap();
                let callee = it.last().unwrap();
                out.push((u32_from_hex(station), u32_from_hex(callee)));
            } else if !out.is_empty() && !t.is_empty() && !t.starts_with("0x") {
                break;
            }
        }
    }
    assert_eq!(out.len(), 25, "§2.1 有序站数机械解析: {out:?}");
    out
}

fn u32_from_hex(s: &str) -> u32 {
    u32::from_str_radix(s.trim_start_matches("0x"), 16).expect("hex va")
}

#[test]
fn ordered_25_stations_transcribed() {
    let n = load_summary_lf(SUM_N);
    let parsed = parse_ordered_stations(&n);
    assert_eq!(STRIP_BODY_STATIONS.len(), 25, "产品站表站数");
    for (i, (station, callee)) in parsed.iter().enumerate() {
        let row = &STRIP_BODY_STATIONS[i];
        assert_eq!(row.station, *station, "站序 {i} 站址");
        assert_eq!(
            row.callee, *callee,
            "站序 {i} callee（原版地址 {station:#x}）"
        );
    }
    // 去重＝18 unique 且与谱表对合
    let mut uniq: Vec<u32> = STRIP_BODY_STATIONS.iter().map(|s| s.callee).collect();
    uniq.sort();
    uniq.dedup();
    assert_eq!(uniq.len(), 18, "25 站去重＝18 unique（勘正+3 后谱）");
    assert_eq!(STRIP_BODY_CALLEES.len(), 18, "谱表行数＝18 unique");
    for va in &uniq {
        assert!(
            STRIP_BODY_CALLEES.iter().any(|c| c.va == *va),
            "谱表覆盖 callee {va:#x}"
        );
    }
}

// ── §2.1b 尾段三站字节钉（谱勘正+3 锚） ──

#[test]
fn tail_three_byte_pins() {
    let n = load_summary_lf(SUM_N);
    let pins = [
        (
            "[pin] 0x6f87b0c5 = ",
            "e8568486ff",
            0x6f87_b0c5,
            0x6f0e_3520,
        ),
        (
            "[pin] 0x6f87b0ca = ",
            "e8a18586ff",
            0x6f87_b0ca,
            0x6f0e_3670,
        ),
        (
            "[pin] 0x6f87b0cf = ",
            "e8ec8586ff",
            0x6f87_b0cf,
            0x6f0e_36c0,
        ),
    ];
    for (key, bytes, station, callee) in pins {
        let line = line_with(&n, key);
        assert!(line.contains(bytes), "尾段字节钉 {key}: {line}");
        // 三站必在产品站表（勘正+3 后补登面）
        assert!(
            STRIP_BODY_STATIONS
                .iter()
                .any(|s| s.station == station && s.callee == callee),
            "尾段三站 {station:#x}→{callee:#x} 在站表"
        );
    }
}

// ── §2.3 callee 谱一跳分类（18 unique 逐行机械对拍） ──

/// 解析摘要 §2.3 一跳分类行：`FUN_… [0x…end) NB <xform|drawband|[thunk…]> callees=… IAT=-`
/// （thunk 行无 callees 字段＝`FUN_6f771f7a [thunk 6B] → <导入目标>` 形）。
fn parse_callee_rows(n: &str) -> Vec<(u32, u32, u16, &'static str, Vec<u32>)> {
    let mut out = Vec::new();
    for l in n.lines() {
        let t = l.trim();
        if !(t.starts_with("FUN_") && (t.contains("callees=") || t.contains("[thunk"))) {
            continue;
        }
        if t.contains("[thunk") && !t.contains("callees=") {
            // thunk 行：`FUN_… [thunk NB] → <target>（path=…）`
            let size: u16 = t
                .split("[thunk ")
                .nth(1)
                .unwrap()
                .split('B')
                .next()
                .unwrap()
                .trim()
                .parse()
                .expect("thunk size B");
            out.push((u32_from_hex(&t[4..12]), 0, size, "[thunk", Vec::new()));
            continue;
        }
        let va = u32_from_hex(&t[4..12]);
        let end = u32_from_hex(t.split('[').nth(1).unwrap().split(')').next().unwrap());
        let after_end = t.split(')').nth(1).unwrap().trim();
        let size: u16 = after_end
            .split('B')
            .next()
            .unwrap()
            .trim()
            .parse()
            .expect("size B");
        let class: &'static str = if after_end.contains("[thunk") {
            "[thunk"
        } else if after_end.contains("drawband") {
            "drawband"
        } else {
            "xform"
        };
        let callees: Vec<u32> = t
            .split("callees=")
            .nth(1)
            .unwrap()
            .split("IAT=")
            .next()
            .unwrap()
            .trim()
            .split(',')
            .filter(|s| s.starts_with("FUN_"))
            .map(|s| u32_from_hex(&s[4..12]))
            .collect();
        out.push((va, end, size, class, callees));
    }
    assert_eq!(out.len(), 18, "§2.3 一跳分类行数机械解析: {out:?}");
    out
}

#[test]
fn callee_spectrum_one_hop_classification() {
    let n = load_summary_lf(SUM_N);
    let doc = load_summary_lf("docs/evidence/e0313.md");
    let rows = parse_callee_rows(&n);
    for (va, end, size, class, callees) in rows {
        let row = STRIP_BODY_CALLEES
            .iter()
            .find(|c| c.va == va)
            .unwrap_or_else(|| panic!("谱表缺 callee {va:#x}"));
        assert_eq!(row.body_end, end, "callee {va:#x} 体界右端");
        assert_eq!(row.size, size, "callee {va:#x} 体字节数");
        match (class, &row.kind) {
            ("xform", StripCalleeKind::Xform { one_hop }) => {
                let expect: Vec<u32> = callees.clone();
                assert_eq!(*one_hop, expect.as_slice(), "callee {va:#x} 一跳状态核");
            }
            ("drawband", StripCalleeKind::DrawBandLeaf) => {
                assert!(callees.is_empty(), "drawband 叶体 callees=0: {va:#x}");
            }
            ("[thunk", StripCalleeKind::SqrtImportThunk) => {
                assert_eq!(va, FN_SQRT_IAT_THUNK, "thunk＝sqrt IAT 转发");
            }
            (c, k) => panic!("callee {va:#x} 分类错：摘要 {c:?} vs 产品 {k:?}"),
        }
    }
    // sqrt 导入触点（§2.3 IAT/thunk pin；path=FUN_6f87a9d0）
    let pin = line_with(&n, "FUN_6f87a9d0->FUN_6f771f7a");
    assert!(pin.contains(SQRT_IMPORT_TARGET), "sqrt 导入目标: {pin}");
    let thunk = STRIP_BODY_CALLEES
        .iter()
        .find(|c| c.va == FN_SQRT_IAT_THUNK)
        .unwrap();
    assert_eq!(thunk.size, 6, "thunk 6B");
    // GL 负结论带界（详情档 FHSTRIP §B：绘制带纵深 GL IAT 名零命中＝直呼闭包内无 GL 提交面）
    let neg = line_with(&doc, "GL IAT 名零命中");
    assert!(
        neg.contains("条带体直呼闭包内无 GL 提交面"),
        "GL 负结论: {neg}"
    );
    assert!(
        ABSENT_FACES.iter().any(|f| f.contains("GL 提交面汇合点")),
        "缺席面声明含 GL 汇合点沿留"
    );
}

// ── E13e §A 门值站分类＋六槽惰性填充门序（EV2 §1.2/§1.4/§1.5/§1.6 机械对拍） ──

/// 解析 e0313o §1.2 门迷宫段逐指令行（`    0x…  mnemonic` 形）→ (地址, 指令文本)。
fn parse_maze_block(o: &str) -> Vec<(u32, String)> {
    let mut out = Vec::new();
    let mut in_block = false;
    for l in o.lines() {
        if l.contains("1.2 门迷宫段") {
            in_block = true;
            continue;
        }
        if in_block && l.contains("1.3 记录基") {
            break;
        }
        if in_block {
            let t = l.trim();
            if let Some(rest) = t.strip_prefix("0x") {
                if let Some(sp) = rest.find(char::is_whitespace) {
                    if let Ok(a) = u32::from_str_radix(&rest[..sp], 16) {
                        out.push((a, rest[sp..].trim().to_string()));
                    }
                }
            }
        }
    }
    assert!(!out.is_empty(), "§1.2 门迷宫段机械解析空");
    out
}

#[test]
fn gate_value_stations_and_fill_blocks_e13e() {
    // e0313m 值站表 7 站全在体内（总计数勘正前原行维持）
    let m = load_summary_lf(SUM_M);
    let line = line_with(&m, "GATE_6FBF16E8 0x6fbf16e8");
    assert!(line.contains(".text imm32 7 站"), "门值站计数: {line}");
    for st in GATE_VALUE_STATIONS {
        assert!(
            line.contains(&format!("{st:x}")),
            "门值站 {st:#x} 在 §2.6 行: {line}"
        );
        assert!(
            st >= FN_STRIP_SUBMIT_BODY && st < STRIP_BODY_END,
            "门值站 {st:#x} 在条带体 [0x6f87a9d0, 0x6f87b0f9)＝独占门"
        );
    }
    assert_eq!(ADDR_STRIP_GATE, 0x6fbf_16e8, "门旗地址");
    // EV2 §1.4 分类勘正：读站恰 1＋回写站 6
    let o = load_summary_lf(SUM_O);
    let l_head = line_with(&o, "1.4 门旗值站分类");
    assert!(
        l_head.contains("读站恰 1") && l_head.contains("回写站 6"),
        "读站恰 1 分类: {l_head}"
    );
    let l_read = line_with(&o, "读站（mov eax,[gate]）＝0x6f87aa49");
    assert_eq!(GATE_READ_STATION, 0x6f87_aa49);
    assert_eq!(ST_GATE_READ, GATE_READ_STATION);
    let l_wb = line_with(&o, "回写站（mov [gate],eax＝a3 形）＝");
    for st in [
        0x6f87_aa63u32,
        0x6f87_aa99,
        0x6f87_aacf,
        0x6f87_ab05,
        0x6f87_ab3b,
        0x6f87_ab71,
    ] {
        assert!(
            l_wb.contains(&format!("{st:x}")),
            "回写站 {st:#x} 在 §1.4 行: {l_wb}"
        );
    }
    // 常量源字节钉（§1.6）→ IDENT_ROW_CONST
    let pin = line_with(&o, "[pin] 0x6f95ac20 = ");
    assert!(
        pin.contains("0000803f000000000000000000000000"),
        "常量源字节钉: {pin}"
    );
    assert_eq!(ADDR_IDENT_ROW_CONST, 0x6f95_ac20);
    assert_eq!(
        IDENT_ROW_CONST,
        [f32::from_bits(0x3f80_0000), 0.0, 0.0, 0.0],
        "常量源 f32 判读＝{{1.0, 0, 0, 0}}"
    );
    // 迷宫尾站
    let l_tail = line_with(&o, "0x6f87ab92  mov ecx, 0x6fbf16ec");
    assert!(!l_tail.is_empty(), "迷宫尾站转录行");
    assert_eq!(ST_MAZE_TAIL_BASE_A_LOAD, 0x6f87_ab92);
    // §1.2 逐指令机械分组 → 六填充块全字段对拍
    let toks = parse_maze_block(&o);
    let mut blocks: Vec<(u32, u32, u32, Vec<u32>, bool)> = Vec::new(); // (bit, test, or, movups 目标, 回写)
    for (a, ins) in &toks {
        if ins.starts_with("test al,") {
            let bit = u32::from_str_radix(
                ins.trim_start_matches("test al,")
                    .trim()
                    .trim_start_matches("0x"),
                16,
            )
            .expect("test bit");
            blocks.push((bit, *a, 0, Vec::new(), false));
        } else if ins.starts_with("or eax,") {
            let last = blocks.last_mut().expect("or 前必有 test");
            last.2 = *a;
        } else if ins.starts_with("movups xmmword ptr [") {
            let tgt = u32::from_str_radix(
                ins.trim_start_matches("movups xmmword ptr [0x")
                    .split(']')
                    .next()
                    .unwrap(),
                16,
            )
            .expect("movups 目标");
            blocks.last_mut().expect("movups 前必有 test").3.push(tgt);
        } else if ins.starts_with("mov dword ptr [0x6fbf16e8], eax") {
            blocks.last_mut().expect("回写前必有 test").4 = true;
        }
    }
    assert_eq!(blocks.len(), 6, "§1.2 机械分组＝六填充块: {blocks:?}");
    assert_eq!(GATE_FILL_BLOCKS.len(), 6);
    let mut or_bits_seen = 0u32;
    for (i, (bit, test, or, movups, wb)) in blocks.iter().enumerate() {
        let blk = &GATE_FILL_BLOCKS[i];
        assert_eq!(blk.slot, i, "块序＝槽序");
        assert_eq!(blk.bit, *bit, "块 {i} 门位");
        assert_eq!(blk.test_station, *test, "块 {i} test 站");
        assert_eq!(blk.or_station, *or, "块 {i} or 站");
        assert!(wb, "块 {i} 回写站在 §1.2 在档");
        assert_eq!(
            blk.writeback_station,
            or + 0xa,
            "块 {i} 回写站＝or+0xa（站距机械核）"
        );
        assert_eq!(movups.len(), 3, "块 {i} movups×3");
        assert_eq!(blk.movups_stations.len(), 3);
        assert_eq!(
            blk.slot_addr, movups[0],
            "块 {i} 槽首行写址＝首个 movups 目标"
        );
        assert_eq!(
            blk.movups_stations[1],
            blk.movups_stations[0] + 0x13,
            "块 {i} row1 movups 站距"
        );
        assert_eq!(
            blk.movups_stations[2],
            blk.movups_stations[1] + 0xe,
            "块 {i} row2 movups 站距"
        );
        for (k, tgt) in movups.iter().enumerate() {
            assert_eq!(
                blk.slot_addr + 0x10 * k as u32,
                *tgt,
                "块 {i} row{k} 目标＝槽首+0x10·{k}"
            );
        }
        or_bits_seen |= blk.bit;
    }
    assert_eq!(or_bits_seen, 0x3f, "六门位并集＝bit0..bit5 全位图");
    // 六槽首行写址谱（§A：16b8/16ec/171c/174c/177c/17ac）
    assert_eq!(
        GATE_FILL_BLOCKS.map(|b| b.slot_addr),
        [
            0x6fbf_16b8,
            0x6fbf_16ec,
            0x6fbf_171c,
            0x6fbf_174c,
            0x6fbf_177c,
            0x6fbf_17ac
        ],
        "六槽首行写址"
    );
}

// ── e0313m §2.4 回调分派段结构站钉 ──

#[test]
fn callback_dispatch_structural_pins() {
    let m = load_summary_lf(SUM_M);
    let pins = [
        ("[pin] 0x6f87a9e1 = ", "8bb784000000", ST_CALLBACK_LOAD),
        ("[pin] 0x6f87a9e9 = ", "745e", ST_CALLBACK_NULL_SKIP),
        ("[pin] 0x6f87a9f6 = ", "8b8f88000000", ST_CTX_LOAD),
        ("[pin] 0x6f87aa1d = ", "ffd6", ST_CALLBACK_CALL),
        ("[pin] 0x6f87aa29 = ", "660fd607", ST_WRITEBACK_START_XY),
        ("[pin] 0x6f87aa3a = ", "660fd6470c", ST_WRITEBACK_END_XY),
        ("[pin] 0x6f87aa42 = ", "c7474801000000", ST_DIRTY_SET),
        ("[pin] 0x6f87aa49 = ", "a1e816bf6f", ST_GATE_READ),
    ];
    for (key, bytes, st) in pins {
        let line = line_with(&m, key);
        assert!(line.contains(bytes), "结构站 {key} 字节钉: {line}");
        assert_eq!(
            st,
            u32_from_hex(key.trim_start_matches("[pin] ").trim_end_matches(" = ")),
            "结构站常量 {key}"
        );
    }
}

// ── E13e §B z 写回站＋E13g 注记升级锚（EV2 §1.1/§1.3/§2.1/§2.4/§3 机械对拍） ──

#[test]
fn z_writeback_and_e13g_anchors() {
    let o = load_summary_lf(SUM_O);
    // z 写回站恰两条（§1.1 全转录＋§1.3 普查双域）
    let l1 = line_with(&o, "0x6f87aa33  mov dword ptr [edi + 8], eax");
    assert!(!l1.is_empty(), "start.z 写回站转录行");
    let l2 = line_with(&o, "0x6f87aa3f  mov dword ptr [edi + 0x14], eax");
    assert!(!l2.is_empty(), "end.z 写回站转录行");
    let census = line_with(&o, "1.3 记录基 [edi+X] 写站普查");
    assert!(census.contains("z 写回定谳"), "普查节题: {census}");
    assert!(o.contains("0x6f87aa33 mov dword ptr [edi + 8], eax"));
    assert!(o.contains("0x6f87aa3f mov dword ptr [edi + 0x14], eax"));
    assert_eq!(ST_WRITEBACK_START_Z, 0x6f87_aa33);
    assert_eq!(ST_WRITEBACK_END_Z, 0x6f87_aa3f);
    // 出参预置装填站（z 槽位）
    assert!(o.contains("0x6f87a9fc  mov dword ptr [esp + 0x44], eax"));
    assert!(o.contains("0x6f87aa03  mov dword ptr [esp + 0x38], eax"));
    assert_eq!(ST_Z_BUFFER_LOAD_START, 0x6f87_a9fc);
    assert_eq!(ST_Z_BUFFER_LOAD_END, 0x6f87_aa03);
    // 分派协议（详情档 §B：edx=&[esp+0x3c]／栈=&[esp+0x30]）
    let doc = load_summary_lf("docs/evidence/e0313.md");
    let l_buf = line_with(&doc, "edx=&[esp+0x3c]＝start 出参缓冲");
    assert!(
        l_buf.contains("z @0x44") && l_buf.contains("0x38"),
        "分派协议: {l_buf}"
    );
    assert_eq!(OUT_BUF_OFFSETS, (0x3c, 0x44, 0x30, 0x38));
    // 记录基写站普查恰五站 {0x0,0x8,0xc,0x14,0x48}（详情档 §B 原句）
    let l_c = line_with(&doc, "写站普查＝恰 {0x0,0x8,0xC,0x14,0x48} 五站完备");
    assert!(!l_c.is_empty(), "五站完备枚举行: {l_c}");
    assert_eq!(RECORD_WRITEBACK_OFFSETS, [0x0, 0x8, 0xc, 0x14, 0x48]);
    // E13g setter 域谱（§3.2b 全转录行）
    assert!(o.contains("0x6f87b1b8  movss dword ptr [ecx + 0x18], xmm0"));
    assert!(o.contains("0x6f87b1bd  mov dword ptr [ecx + 0x48], 1"));
    assert!(o.contains("0x6f87b1d6  mov dword ptr [ecx + 0x38], eax"));
    assert!(o.contains("0x6f87b1ef  mov dword ptr [ecx + 0x38], eax"));
    assert_eq!(
        FN_SETTER_ASL_18, 0x6f87_b1b0,
        "+0x18 setter（AvgSegLen＋自带置脏）"
    );
    assert_eq!(FN_SETTER_38_REC, 0x6f87_b1d0);
    assert_eq!(FN_SETTER_38_INDEXED, 0x6f87_b1e0);
    // resolver/sister 柄壳（§3.1/§3.2 全转录）
    assert!(
        o.contains("0x6f76f5af  call 0x6f87b200"),
        "resolver→索引式装配"
    );
    assert!(
        o.contains("0x6f76f593  call 0x6f87b1e0"),
        "sister→索引级 setter"
    );
    assert!(o.contains("0x6f76f5b5  ret 4"), "resolver ret 4");
    assert_eq!(FN_RESOLVER_SHELL, 0x6f76_f5a0);
    assert_eq!(FN_SISTER_SHELL, 0x6f76_f580);
    assert_eq!(ASM_INDEXED_CALLER, 0x6f76_f5af);
    // wrapper vt 谱（§2.4：call [eax+0x5c]/[eax+0x50]/[eax+0x54]）
    assert!(o.contains("call dword ptr [eax + 0x5c]"));
    assert!(o.contains("call dword ptr [eax + 0x50]"));
    assert!(o.contains("call dword ptr [eax + 0x54]"));
    assert_eq!(DEVICE_VT_SLOTS, (0x50, 0x54, 0x58, 0x5c));
    assert_eq!(FN_BASE_A_WRAPPER, 0x6f0e_3970);
    assert_eq!(FN_BASE_B_WRAPPER, 0x6f0e_39e0);
    assert_eq!(FN_THIRD_IDENTITY, 0x6f0e_3950);
    // 基区物理形态（§2.1 文件映射尾 0x6fbb8000；详情档 §D「BSS 型零页」原句）
    let l_phys = line_with(&o, "文件映射尾=0x6fbb8000");
    assert!(l_phys.contains("rawsz=0x5f000"), "物理形态: {l_phys}");
    let l_bss = line_with(&doc, "全在未初始化尾＝BSS 型零页");
    assert!(l_bss.contains("0x6fbb8000"), "BSS 零页原句: {l_bss}");
    assert_eq!(DATA_RAW_TAIL_VA, 0x6fbb_8000);
}

// ── §2.2 恒等基装卸五站带钉实参（E-0295 事实㉑ 四站恒等实参） ──

#[test]
fn identity_basis_ops_pinned() {
    let n = load_summary_lf(SUM_N);
    let line = line_with(&n, "恒等基装卸五站");
    assert!(
        line.contains("0x6f87abb7/0x6f87b0d9→FUN_6f0e39e0")
            && line.contains("0x6f87abc1/0x6f87b0e3→FUN_6f0e3970")
            && line.contains("0x6f87b0ef→FUN_6f0e3950"),
        "五站对合: {line}"
    );
    let m = load_summary_lf(SUM_M);
    // E-0295 事实㉑ 四站实参（起始 0x6fbf16b8×2，收尾 0x6fbf16ec/0x6fbf171c）＝详情档原文
    let e295 = load_summary_lf("docs/evidence/e0295.md");
    let line = line_with(&e295, "四站实参均为静态恒等常量");
    assert!(
        line.contains("起始 0x6fbf16b8×2，收尾 0x6fbf16ec/0x6fbf171c"),
        "四站恒等实参（E-0295 事实㉑）: {line}"
    );
    // 起始两站共用源（§2.6 imm32 站含 abb3/abbd 两站）；收尾源 imm32 站对合。
    // 注意：§2.6 行的 IDENT_B/IDENT_A/IDENT_2 前缀＝探针按地址枚举的恒等对象标号，
    // 非基 A/B 槽位名；本断言只取站址（b0d5→39e0 基 B wrapper／b0df→3970 基 A
    // wrapper），wrapper 身份＝E-0295 事实㉑（39e0 全库 17 站／3970 全库 16 站）。
    let l_start = line_with(&m, "IDENT_B_6FBF16B8 0x6fbf16b8");
    assert!(
        l_start.contains("6f87abb3") && l_start.contains("6f87abbd"),
        "起始两站实参 imm32 站: {l_start}"
    );
    assert!(
        line_with(&m, "IDENT_A_6FBF16EC").contains("6f87b0d5"),
        "收尾基 B wrapper 源 imm32 站（b0d5）"
    );
    assert!(
        line_with(&m, "IDENT_2_6FBF171C").contains("6f87b0df"),
        "收尾基 A wrapper 源 imm32 站（b0df）"
    );
    // 第三恒等站 edx/ecx 钉（§2.3 转录行＋e0313n §2.2）
    let line = line_with(&m, "0x6f87b0e8");
    assert!(
        line.contains("mov edx, 0x6fbf177c"),
        "第三站 edx 源钉（§2.3 尾段转录）: {line}"
    );
    let line = line_with(&m, "0x6f87b0ed");
    assert!(line.contains("xor ecx, ecx"), "第三站 ecx=0 钉: {line}");
    assert!(
        line_with(&n, "恒等基装卸五站").contains("edx=0x6fbf177c, ecx=0"),
        "第三站实参（e0313n §2.2）"
    );
    assert_eq!(ADDR_IDENT_SRC_START, 0x6fbf_16b8);
    assert_eq!(ADDR_IDENT_SRC_END_BASE_B, 0x6fbf_16ec);
    assert_eq!(ADDR_IDENT_SRC_END_BASE_A, 0x6fbf_171c);
    assert_eq!(ADDR_IDENT_SRC_THIRD, 0x6fbf_177c);
    assert_eq!(IDENTITY_BASIS_OPS.len(), 5, "恒等装卸五站");
    assert_eq!(IDENTITY_BASIS_OPS[0].seq, 3);
    assert_eq!(IDENTITY_BASIS_OPS[0].callee, FN_BASE_B_WRAPPER);
    assert_eq!(IDENTITY_BASIS_OPS[0].src, ADDR_IDENT_SRC_START);
    assert_eq!(IDENTITY_BASIS_OPS[1].arg_form, IdentityArgForm::MovEcxSrc);
    assert_eq!(IDENTITY_BASIS_OPS[2].src, ADDR_IDENT_SRC_END_BASE_B);
    assert_eq!(IDENTITY_BASIS_OPS[3].src, ADDR_IDENT_SRC_END_BASE_A);
    assert_eq!(IDENTITY_BASIS_OPS[4].callee, FN_THIRD_IDENTITY);
    assert_eq!(
        IDENTITY_BASIS_OPS[4].arg_form,
        IdentityArgForm::MovEdxXorEcx
    );
    // 五站全在有序 25 站表内同址同目标
    for op in IDENTITY_BASIS_OPS {
        let row = STRIP_BODY_STATIONS
            .iter()
            .find(|s| s.station == op.station)
            .unwrap_or_else(|| panic!("恒等站 {:#x} 不在站表", op.station));
        assert_eq!(
            row.callee, op.callee,
            "恒等站 {:#x} callee 对合",
            op.station
        );
    }
}

// ── e0313m §2.5/§2.5b 记录槽位零初始化与装配体机制 ──

fn bare_record() -> war3::world_runtime::fx_env::lightning::LightningRecord {
    war3::world_runtime::fx_env::lightning::LightningRecord {
        start: [0.0, 0.0, 0.0],
        end: [100.0, 0.0, 0.0],
        avg_seg_len: 20.0,
        width: 10.0,
        color: 0xFF80_4020,
        noise_scale: 0.5,
        tex_coord_scale: 2.0,
        duration: 3.0,
        dirty: false,
        points: Vec::new(),
        verts_b: Vec::new(),
        uv: Vec::new(),
        index_words: Vec::new(),
        uv_phase: 0.0,
        texture_path: None,
        active: true,
        // E13b：ctor FUN_6f879ed0 站 0x6f879f7d/0x6f879f87 零初始化
        strip_slot80: 0,
        strip_callback: 0,
        strip_callback_ctx: 0,
    }
}

#[test]
fn assembler_mechanism_and_ctor_zero_init() {
    let m = load_summary_lf(SUM_M);
    // ctor 零初始化站（§2.5）
    let line = line_with(&m, "0x6f879f7d");
    assert!(
        line.contains("mov dword ptr [esi + 0x80], 0"),
        "ctor +0x80 零初始化站: {line}"
    );
    let line = line_with(&m, "0x6f879f87");
    assert!(
        line.contains("mov dword ptr [esi + 0x84], 0"),
        "ctor +0x84 零初始化站: {line}"
    );
    // 装配体头钉与写面（§2.5b）
    assert!(
        m.contains("[pin] 0x6f87b200 = 558bec8b4908"),
        "索引式装配体头钉"
    );
    assert!(m.contains("[pin] 0x6f87b210 = 8b0481"), "取记录站钉");
    assert!(m.contains("[pin] 0x6f87b213 = 89b088000000"), "写 ctx 站钉");
    assert!(
        m.contains("[pin] 0x6f87b219 = 899084000000"),
        "写 callback 站钉"
    );
    assert!(
        m.contains("[pin] 0x6f87b230 = 558bec8b5508"),
        "记录级装配体头钉"
    );
    assert_eq!(FN_ASSEMBLE_INDEXED, 0x6f87_b200);
    assert_eq!(FN_ASSEMBLE_PAIR, 0x6f87_b230);
    assert_eq!(ST_ASM_INDEXED_FETCH, 0x6f87_b210);
    assert_eq!(ST_ASM_INDEXED_CTX, 0x6f87_b213);
    assert_eq!(ST_ASM_INDEXED_CB, 0x6f87_b219);
    assert_eq!(ST_ASM_PAIR_CB, 0x6f87_b238);
    assert_eq!(ST_ASM_PAIR_CTX, 0x6f87_b241);
    let line = line_with(&m, "callers(FUN_6f87b200) = ['0x6f76f5af']");
    assert!(!line.is_empty(), "索引式装配体 E8 恰一站");
    assert_eq!(ASM_INDEXED_CALLER, 0x6f76_f5af);
    assert_eq!(FN_ASM_INDEXED_CALLER_HOST, 0x6f76_f5a0);

    // 产品装配机制：索引式（先写 ctx 后写 callback＝站序）
    let mut mgr = LightningManager::new();
    mgr.records.push(bare_record());
    assert!(mgr.install_strip_callback_indexed(0, 0xdead_beef, 0x1234_5678));
    let rec = &mgr.records[0];
    assert_eq!(rec.strip_callback_ctx, 0x1234_5678, "+0x88 ctx");
    assert_eq!(rec.strip_callback, 0xdead_beef, "+0x84 callback");
    assert_eq!(rec.strip_slot80, 0, "+0x80 保留槽＝零值承载（角色未定谳）");
    assert!(!mgr.install_strip_callback_indexed(9, 1, 1), "越界拒绝");
    // 记录级（{callback,ctx} 对拷）
    let mut rec = bare_record();
    rec.install_strip_callback_pair(0x1111_2222, 0x3333_4444);
    assert_eq!(
        (rec.strip_callback, rec.strip_callback_ctx),
        (0x1111_2222, 0x3333_4444)
    );
}

// ── §2.3 壳逆序遍历＋旗表跳过（骨架行为向量） ──

#[test]
fn shell_reverse_order_and_flag_skip() {
    // 壳全式（e0313m §2.3 转录）：[mgr+4] 计数逆序 dec、[mgr+0x28] 旗表 0 跳过、
    // [mgr+8] 数组逐条 call（站 0x6f87b120）
    let m = load_summary_lf(SUM_M);
    let line = line_with(&m, "0x6f87b113");
    assert!(line.contains("dec esi"), "逆序 dec: {line}");
    let line = line_with(&m, "0x6f87b114");
    assert!(
        line.contains("cmp dword ptr [eax + esi*4], 0"),
        "旗表读站: {line}"
    );
    let line = line_with(&m, "0x6f87b118");
    assert!(line.contains("je 0x6f87b125"), "0 跳过: {line}");
    let line = line_with(&m, "call 0x6f87a9d0");
    assert!(
        line.contains("0x6f87b120"),
        "逐记录调用站（§2.3 壳转录）: {line}"
    );
    assert_eq!(STRIP_SHELL_END, 0x6f87_b12b, "壳体界右端");
    assert_eq!(
        STRIP_BODY_END, 0x6f87_b0f9,
        "体界右端（b0f9 ret＋int3 padding）"
    );

    let mut recs = vec![bare_record(), bare_record(), bare_record()];
    recs[1].active = false; // 旗表 0 跳过
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
    // 逆序 dec：i=2→1→0；旗 0 跳过 i=1
    assert_eq!(
        report.visited,
        vec![2, 0],
        "逆序访问（emu M.order 同族遍历）"
    );
    assert_eq!(report.skipped, vec![1], "旗表 0 跳过");
    assert_eq!(
        report.gate_value, 0x3f,
        "门旗末值＝六位全置（首记录体惰性填充后）"
    );
    // 每记录骨架 journal 形：Begin→(回调段)→GateRead→(GateFill×k)→25 站→End
    let count = |pred: &dyn Fn(&LightningStripEvent) -> bool| {
        report.journal.iter().filter(|e| pred(e)).count()
    };
    let is_record_begin =
        |e: &LightningStripEvent| matches!(e, LightningStripEvent::RecordBegin { .. });
    let is_gate = |e: &LightningStripEvent| matches!(e, LightningStripEvent::GateRead { .. });
    assert_eq!(count(&is_record_begin), 2, "每访问记录一次 Begin");
    assert_eq!(count(&is_gate), 2, "每记录体各读门旗一次（EV2 §1.4）");
}

// ── §2.4 回调分派段骨架行为（写回面＋脏位回置／跳过／缺席三支） ──

#[test]
fn callback_dispatch_write_back_dirty_and_absent() {
    // 分派＋resolver 命中：出参预置→全 6 浮点写回（两 movq＋两 mov z）＋[rec+0x48]=1
    let mut recs = vec![bare_record()];
    recs[0].install_strip_callback_pair(0xabcd_1234, 0x77);
    recs[0].start = [10.0, 20.0, 11.0];
    recs[0].end = [30.0, 40.0, 22.0];
    let mut called: Vec<(u32, u32)> = Vec::new();
    let mut resolver = |token: u32, ctx: u32, out: &mut StripEndpointPair| {
        called.push((token, ctx));
        // 出参预置断言（装填站 0x6f87a9f2/a9fc/aa11/aa03 面：两端点全值先入缓冲）
        assert_eq!(out.start, [10.0, 20.0, 11.0], "start 出参预置＝记录现值");
        assert_eq!(out.end, [30.0, 40.0, 22.0], "end 出参预置＝记录现值");
        out.start = [1.0, 2.0, 30.0];
        out.end = [3.0, 4.0, 60.0];
    };
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, Some(&mut resolver));
    assert_eq!(called, vec![(0xabcd_1234, 0x77)], "分派站 ecx=ctx 形");
    // 写回面＝记录基五站 {0x0,0x8,0xc,0x14,0x48}
    assert_eq!(
        recs[0].start[0..2],
        [1.0, 2.0],
        "0x6f87aa29 movq [rec..+8)＝start.x,y"
    );
    assert_eq!(
        recs[0].start[2], 30.0,
        "0x6f87aa33 mov [rec+8]＝start.z（E13e 勘正消费）"
    );
    assert_eq!(
        recs[0].end[0..2],
        [3.0, 4.0],
        "0x6f87aa3a movq [rec+0xc..+0x14)＝end.x,y"
    );
    assert_eq!(
        recs[0].end[2], 60.0,
        "0x6f87aa3f mov [rec+0x14]＝end.z（E13e 勘正消费）"
    );
    assert!(recs[0].dirty, "0x6f87aa42 mov dword [rec+0x48],1");
    assert!(report.journal.iter().any(|e| matches!(
        e,
        LightningStripEvent::CallbackDispatch {
            token: 0xabcd_1234,
            ctx: 0x77,
            ..
        }
    )));

    // 回调空→跳过分派直达门（je 0x6f87aa49）：端点（含 z）/脏位零触碰
    let mut recs = vec![bare_record()];
    recs[0].start = [9.0, 0.0, 5.0];
    recs[0].end = [0.0, 8.0, 6.0];
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
    assert_eq!(recs[0].start, [9.0, 0.0, 5.0], "跳过支端点不变（含 z）");
    assert_eq!(recs[0].end, [0.0, 8.0, 6.0], "跳过支端点不变（含 z）");
    assert!(!recs[0].dirty, "跳过支不置脏");
    assert!(
        report
            .journal
            .iter()
            .any(|e| matches!(e, LightningStripEvent::CallbackSkip { .. })),
        "CallbackSkip 事件"
    );

    // token 置位而产品无变换体＝缺席登记（不写回、不清脏、不猜变换）
    let mut recs = vec![bare_record()];
    recs[0].install_strip_callback_pair(0xfeed_face, 0x99);
    recs[0].dirty = false;
    recs[0].start = [7.0, 0.0, 3.0];
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
    assert_eq!(recs[0].start, [7.0, 0.0, 3.0], "缺席支端点不变（含 z）");
    assert!(!recs[0].dirty, "缺席支不置脏（非引擎复刻面）");
    assert!(report.journal.iter().any(|e| matches!(
        e,
        LightningStripEvent::CallbackDispatchAbsentBody {
            token: 0xfeed_face,
            ctx: 0x99,
            ..
        }
    )));
}

// ── §2.1 站序 trace journal（恒等装卸站取代普通站事件） ──

#[test]
fn station_trace_journal_order() {
    let mut recs = vec![bare_record()];
    let mut basis = StripIdentityBasis::default();
    let report = submit_strips(&mut recs, &mut basis, None);
    let mut station_events: Vec<(u8, u32, u32)> = Vec::new();
    for e in &report.journal {
        match e {
            LightningStripEvent::StationCall {
                seq,
                station,
                callee,
            } => {
                station_events.push((*seq, *station, *callee));
            }
            LightningStripEvent::IdentityBasis {
                seq,
                station,
                callee,
                ..
            } => {
                station_events.push((*seq, *station, *callee));
            }
            _ => {}
        }
    }
    assert_eq!(station_events.len(), 25, "每记录 25 站 trace");
    for (i, (seq, station, callee)) in station_events.iter().enumerate() {
        let row = &STRIP_BODY_STATIONS[i];
        assert_eq!(*seq as usize, i, "trace 序号连续");
        assert_eq!(*station, row.station, "trace 站址 {i}");
        assert_eq!(*callee, row.callee, "trace callee {i}");
    }
    // 恒等装卸五站以 IdentityBasis 事件承载（带钉源地址）
    let identity_seqs: Vec<u8> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::IdentityBasis { seq, src, .. } => Some((*seq, *src)),
            _ => None,
        })
        .map(|(seq, _)| seq)
        .collect();
    assert_eq!(identity_seqs, vec![3, 4, 22, 23, 24], "恒等五站 seq");
    assert!(
        report.journal.iter().any(|e| matches!(
            e,
            LightningStripEvent::IdentityBasis { src, arg_form: IdentityArgForm::MovEdxXorEcx, .. }
                if *src == ADDR_IDENT_SRC_THIRD
        )),
        "第三恒等站 edx/ecx 形"
    );
}

// ── 显式缺席登记面（E13e/E13f/E13g 消费后余额＝EV2 §G 沿留不越证） ──

#[test]
fn absent_faces_declared() {
    // 详情档产品边界原句（e0313.md FHSTRIP §B「产品边界」）
    let doc = load_summary_lf(DOC_E0313);
    let line = line_with(&doc, "绘制序列业务命名");
    assert!(
        line.contains("沿留不越证") || line.contains("＝沿留不越证"),
        "详情档「业务命名沿留不越证」: {line}"
    );
    // EV2/EV3/EV4/EV5 已定谳面销案：不得再以缺席面出现（EV5 §F 清账＝W4 余额七项中六面）
    for resolved in [
        "分支迷宫",
        "z 分量写回站未转录",
        "48B 值未字节 dump",
        "sqrt 精度路径",
        "站间 mov 级状态装载角色",
        "恒等基槽消费序映射",
        "[rec+0x38] 域业务名",
        "[0x6fbf16b0] 清零站",
        "待提交队列每帧冲刷体",
        "噪声容器填充体逐指令",
        "[rec+0x1c] 宽度域写方",
        "除数门 afcc/afd9",
        // EV5 §F 清账六面（E13r–E13w 落码销案）
        "回调 esi 目标实现体（resolver 变换业务真身",
        "resolver 16 宿主业务域＝resolver 显式注入口径",
        "栈参通路逐字节＝EV4 §F2 契约推导不越证",
        "叶体 4+1 调用点数值向量面＝EV3 §G7 原样",
        "FUN_6f87b390 Width setter 死站成因（E8/E9/dword 三通道零引用在案；未接线残留 vs 表间接）",
        "dev+0x18 代际戳递增方与值队列 [dev+0x04] 消费方",
        // EV6 §G 清账五面（E13x/E13y/E13z/E13aa/E13ab 落码销案）
        "[dev+0x5c] 累计值业务读方",
        "回调三体虚槽属主类与业务名",
        "resolver 其余宿主域归类",
        "0x6f87ada8 以远",
        "slot13 体 0x6f0e7440 剩余段",
        // EV7 §A/§B/§C/§D 清账四面（E13ad/E13ae/E13af/E13ag 落码销案）
        "回调属主类其余面（FUN_6f6b2b50 八表共享前驱体／FUN_6f76f5a0 安装体真身／",
        "FUN_6f66edb0 快路后半段变换链（FUN_6f8826f0/FUN_6f4df530/FUN_6f669be0 逐体）＝EV6 §G4 沿留",
        "八族父类 vtable 其余槽（CMissile 族 52 槽域＝E-0250 行715）＝EV6 §G5 对象域沿留",
        // EV8 §H1/H5 清账（E13ak–E13ao 落码销案＝129 体逐体＋表尾真身全转录）
        "八族主表 18 差异槽槽体内部＋表尾异质数据完整解读＝EV7 §H1/H5 沿留",
        // EV9 §I.4 清账（E13as–E13av 消费销案＝s35/s36 业务名定谳＋s10 负结论）
        "业务名未证＝EV8 §I.4",
        // EV10 §A 清账（E13aw 消费销案＝TRef 型签门 edx 实参定谳）
        "s35 A 组 5 站 esi/edi 语义弱证比较消费面沿留",
        // EV11 §A/§B 清账（消费销案＝写通核 95%＋352 站分类闭合）
        "长尾 callee＋352 窗未解直压站沿留归后续取证窗或运行期对拍（EV10 §F.1）",
        // EV12 §A 清账（消费销案＝631/631（100%）静态全闭·EV11 余量句销案）
        "余量＝27 个 1 站对沿留（运行期对拍可一并覆盖）",
    ] {
        assert!(
            ABSENT_FACES.iter().all(|f| !f.contains(resolved)),
            "已定谳面「{resolved}」仍在缺席声明中"
        );
    }
    // EV8 §I 沿留余额关键 token 在产品声明中逐项可查
    let keys = [
        "vt 其余槽目标体内部",
        "帧统计/帧调度/索引 getter",
        "条带体尾段",
        "槽6 接收方类名",
        "运行期未证四点",
        "业务名",
        "驱动宿主运行期接线",
    ];
    for k in keys {
        assert!(
            ABSENT_FACES.iter().any(|f| f.contains(k)),
            "缺席面声明缺「{k}」"
        );
    }
    assert_eq!(ABSENT_FACES.len(), 7, "缺席面余额＝EV6 §G 七面");
}

// ── E13e §A 门序行为（六槽惰性恒等填充＝填一次永跳） ──

#[test]
fn gate_fill_sequence_and_identity_basis() {
    // 基区缺省＝BSS 零页形态（E13g §D：.data 未初始化尾＝PE 文件零初始字节）
    let mut basis = StripIdentityBasis::default();
    assert_eq!(basis.gate, 0);
    assert!(basis.slots.iter().all(|s| s.iter().all(|&v| v == 0.0)));
    // 两记录：首记录体填六槽（门位 0→逐块填充），次记录读 0x3f 零填充
    let mut recs = vec![bare_record(), bare_record()];
    let report = submit_strips(&mut recs, &mut basis, None);
    let gate_fills: Vec<(usize, u32, u32)> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::GateFill {
                slot,
                bit,
                slot_addr,
            } => Some((*slot, *bit, *slot_addr)),
            _ => None,
        })
        .collect();
    assert_eq!(
        gate_fills,
        vec![
            (0, 1, 0x6fbf_16b8),
            (1, 2, 0x6fbf_16ec),
            (2, 4, 0x6fbf_171c),
            (3, 8, 0x6fbf_174c),
            (4, 0x10, 0x6fbf_177c),
            (5, 0x20, 0x6fbf_17ac),
        ],
        "门序＝bit0..bit5 逐块填充（GATE_FILL_BLOCKS 序）"
    );
    assert_eq!(report.gate_value, 0x3f, "填充后门旗＝六位全置");
    // journal 形：壳逆序处理（i=1 先行＝其体惰性填充全部六槽）；i=0 体读 0x3f 零填充
    let second_body = report
        .journal
        .iter()
        .position(|e| matches!(e, LightningStripEvent::RecordBegin { index: 0 }))
        .expect("第二处理记录（index 0）Begin");
    let reads: Vec<u32> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::GateRead { value } => Some(*value),
            _ => None,
        })
        .collect();
    assert_eq!(
        reads,
        vec![0, 0x3f],
        "读序＝先处理体 0／后处理体 0x3f（惰性可见）"
    );
    let fills_before_second: usize = report.journal[..second_body]
        .iter()
        .filter(|e| matches!(e, LightningStripEvent::GateFill { .. }))
        .count();
    assert_eq!(
        fills_before_second, 6,
        "全部填充发生在先处理记录体（逆序首体＝index 1）"
    );
    // 恒等基区值（E13g §D：movups×3 同常量三写＝平铺 [1,0,0,0]×3
    // ＝3×4 列主序恒等，物理序列字节级钉）
    let ident: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    for s in &basis.slots {
        assert_eq!(*s, ident, "槽＝恒等阵平铺（列主序 col0..col3）");
    }
    assert_eq!(&ident[0..3], &[1.0, 0.0, 0.0], "col0");
    assert_eq!(&ident[3..6], &[0.0, 1.0, 0.0], "col1");
    assert_eq!(&ident[6..9], &[0.0, 0.0, 1.0], "col2");
    assert_eq!(&ident[9..12], &[0.0, 0.0, 0.0], "平移列");
    // 填一次永跳：第二次 submit 零 GateFill
    let report2 = submit_strips(&mut recs, &mut basis, None);
    assert!(
        report2
            .journal
            .iter()
            .all(|e| !matches!(e, LightningStripEvent::GateFill { .. })),
        "第二次提交零填充（位 1 已填全跳）"
    );
    assert_eq!(report2.gate_value, 0x3f);
    // 部分预置门旗：位 0/5 已置→只填槽 1..4
    let mut basis = StripIdentityBasis::default();
    basis.gate = 0x21;
    let mut recs = vec![bare_record()];
    let report = submit_strips(&mut recs, &mut basis, None);
    let filled: Vec<usize> = report
        .journal
        .iter()
        .filter_map(|e| match e {
            LightningStripEvent::GateFill { slot, .. } => Some(*slot),
            _ => None,
        })
        .collect();
    assert_eq!(
        filled,
        vec![1, 2, 3, 4],
        "位 1 已填跳过槽 0／位 0x20 已填跳过槽 5"
    );
    assert!(
        basis.slots[0].iter().all(|&v| v == 0.0),
        "槽 0 未填充保持 BSS 零"
    );
    assert!(
        basis.slots[5].iter().all(|&v| v == 0.0),
        "槽 5 未填充保持 BSS 零"
    );
    assert_eq!(report.gate_value, 0x3f);
}

// ── E13f 顶点数学叶体双体转录向量（逐指令序独立预推；期望值不取自实现输出） ──

#[test]
fn math_primitives_e13f() {
    // 站谱对合：条带体绘制中段 4×FUN_6f1aa530（seq 5/6/8/9）＋尾段 1×FUN_6f1ab2d0（seq 10）
    let xform_seqs: Vec<u8> = STRIP_BODY_STATIONS
        .iter()
        .enumerate()
        .filter(|(_, s)| s.callee == 0x6f1a_a530)
        .map(|(i, _)| i as u8)
        .collect();
    assert_eq!(xform_seqs, vec![5, 6, 8, 9], "4×矩阵×点站");
    let accum_seqs: Vec<u8> = STRIP_BODY_STATIONS
        .iter()
        .enumerate()
        .filter(|(_, s)| s.callee == 0x6f1a_b2d0)
        .map(|(i, _)| i as u8)
        .collect();
    assert_eq!(accum_seqs, vec![10], "1×平移列累加站");
    // A1 恒等基区阵（门序填充值）×任意点＝点本身（平移列零）
    let ident: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    assert_eq!(
        matrix_point_xform(&[3.0, -5.0, 0.25], &ident),
        [3.0, -5.0, 0.25],
        "恒等阵×点"
    );
    // A2 整数精确向量（m=[1..12] 列主序，v=(3,5,7)→(82,98,114)）
    let m2: [f32; 12] = [
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
    ];
    assert_eq!(
        matrix_point_xform(&[3.0, 5.0, 7.0], &m2),
        [82.0, 98.0, 114.0],
        "A2 整数精确"
    );
    // A3 顺序敏感向量（体转录 j1 先序独立预推；朴素 j0 先序位型不同）
    let m3: [f32; 12] = [0.5, 1.5, 2.5, 3.5, 4.5, 5.5, 6.5, 7.5, 8.5, 9.5, 10.5, 11.5];
    let a3 = matrix_point_xform(&[0.1, 0.2, 0.3], &m3);
    assert_eq!(
        [a3[0].to_bits(), a3[1].to_bits(), a3[2].to_bits()],
        [0x4143_3333, 0x415c_cccd, 0x4176_6666],
        "A3 位型＝asm 序 python 独立预推（12.1999998/13.8/15.4）"
    );
    // B1 恒等基区阵平移列累加＝translation←v（T(v)·I 增量式）
    let mut m = ident;
    translate_column_accum(&mut m, &[3.0, 5.0, 7.0]);
    assert_eq!(
        m,
        [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 3.0, 5.0, 7.0]
    );
    // B2 整数精确（平移列 10/11/12 += Σ→82/98/114；基九元零触碰）
    let mut m = m2;
    translate_column_accum(&mut m, &[3.0, 5.0, 7.0]);
    assert_eq!(&m[..9], &m2[..9], "基九元零触碰");
    assert_eq!(&m[9..], &[82.0, 98.0, 114.0], "B2 平移列累加");
    // B3 顺序敏感位型（与 A3 同和式累加到旧平移列上）
    let mut m = m3;
    translate_column_accum(&mut m, &[0.1, 0.2, 0.3]);
    assert_eq!(
        [m[9].to_bits(), m[10].to_bits(), m[11].to_bits()],
        [0x4143_3333, 0x415c_cccd, 0x4176_6666],
        "B3 位型＝asm 序 python 独立预推"
    );
    assert_eq!(&m[..9], &m3[..9], "B3 基九元零触碰");
    // E13f 签名钉：RET 4／返回 EAX=out（产品以返回值承载 out）；两体 callees 空
    for va in [0x6f1a_a530u32, 0x6f1a_b2d0] {
        let row = STRIP_BODY_CALLEES.iter().find(|c| c.va == va).unwrap();
        assert!(
            matches!(row.kind, StripCalleeKind::DrawBandLeaf),
            "callee {va:#x}＝绘制带叶体（callees=0 双证）"
        );
    }
}

// ── E13h 六槽消费序三角角色＋站间 mov 十站命名（EV3 §A/§1/§3 机械对拍） ──

#[test]
fn slot_roles_and_consumer_order_e13h() {
    let p = load_summary_lf(SUM_P);
    // §1 全镜像普查行：slot3 恰 6 站／slot4 恰 3 站／slot5 恰 4 站（EV2 §2.2 漏两址勘正）
    for (needle, stations, tag) in [
        ("SLOT3_174C", &SLOT3_CENSUS_STATIONS[..], "slot3"),
        ("SLOT4_177C", &SLOT4_CENSUS_STATIONS[..], "slot4"),
        ("SLOT5_17AC", &SLOT5_CENSUS_STATIONS[..], "slot5"),
    ] {
        let line = line_with(&p, needle);
        for st in stations {
            assert!(
                line.contains(&format!(".text@0x{st:x}")),
                "{tag} 值站 0x{st:x} 在普查行: {line}"
            );
        }
    }
    assert_eq!(SLOT3_ADDR, 0x6fbf_174c);
    assert_eq!(SLOT4_ADDR, 0x6fbf_177c);
    assert_eq!(SLOT5_ADDR, 0x6fbf_17ac);
    // 三角角色表（EV3 §A 定谳：恒等源 slot0／保存槽 slot1·2·4／工作阵 slot3·5）
    assert_eq!(
        SLOT_ROLES,
        [
            StripSlotRole::IdentitySource,
            StripSlotRole::SaveSlot {
                device_domain: 0x16c
            },
            StripSlotRole::SaveSlot {
                device_domain: 0x13c
            },
            StripSlotRole::WorkMatrix {
                source_slot: 0x6fbf_171c
            },
            StripSlotRole::SaveSlot {
                device_domain: 0x1a4
            },
            StripSlotRole::WorkMatrix {
                source_slot: 0x6fbf_16b8
            },
        ],
        "六槽三角角色＝EV3 §A 定谳分派"
    );
    // 状态前段五站（§1.1 逐站转录：mov 装载行＋call 行双核对合）
    let sec11 = section(&p, "1.1 状态前段", "1.2 槽 3");
    let front = [
        (
            0x6f87_ab92u32,
            "0x6fbf16ec",
            0x6f87_ab97u32,
            "call 0x6f0e3ad0",
        ),
        (0x6f87_ab9c, "0x6fbf171c", 0x6f87_aba1, "call 0x6f0e3a00"),
        (0x6f87_aba6, "0x6fbf177c", 0x6f87_abad, "call 0x6f0e39f0"),
        (0x6f87_abb2, "0x6fbf16b8", 0x6f87_abb7, "call 0x6f0e39e0"),
        (0x6f87_abbc, "0x6fbf16b8", 0x6f87_abc1, "call 0x6f0e3970"),
    ];
    for (load, slot_imm, call, callee_frag) in front {
        let l1 = line_with(sec11, &format!("0x{load:x} "));
        assert!(
            l1.contains(slot_imm),
            "前段 {load:x} 槽指针装载 {slot_imm}: {l1}"
        );
        let l2 = line_with(sec11, &format!("0x{call:x} "));
        assert!(
            l2.contains(callee_frag),
            "前段 {call:x} {callee_frag}: {l2}"
        );
        assert!(
            FRONT_SEGMENT_STATIONS.contains(&load),
            "前段五站互斥表含 {load:x}"
        );
    }
    assert_eq!(
        FRONT_SEGMENT_STATIONS.len(),
        5,
        "前段 mov imm32 站恰 5＝互斥完备"
    );
    assert_eq!(
        SLOT_STATE_OPS
            .iter()
            .filter(|op| op.load_station < 0x6f87_ac00)
            .count(),
        5,
        "十站表中前段五站（保存三＋恒等装载二）"
    );
    // 十站命名表 vs 摘要 §3 站表（站/callee 机械对合＋op 语义原句在档）
    let sec3 = section(&p, "站表（mov imm32 起点", "== §4");
    let rows = [
        (
            0x6f87_ab92u32,
            0x6f87_ab97u32,
            "3ad0",
            "设备基 B 保存→slot1",
        ),
        (0x6f87_ab9c, 0x6f87_aba1, "3a00", "设备基 A 保存→slot2"),
        (0x6f87_aba6, 0x6f87_abad, "39f0", "矩阵槽带 0 保存→slot4"),
        (0x6f87_abb2, 0x6f87_abb7, "39e0", "恒等装载→设备基 B"),
        (0x6f87_abbc, 0x6f87_abc1, "3970", "恒等装载→设备基 A"),
        (0x6f87_afef, 0x6f87_b041, "b2d0", "平移列累加（纹理平移阵）"),
        (0x6f87_b046, 0x6f87_b04d, "3950", "槽带装载（slot5 卸载）"),
        (0x6f87_b0d4, 0x6f87_b0d9, "39e0", "基 B 恢复"),
        (0x6f87_b0de, 0x6f87_b0e3, "3970", "基 A 恢复"),
        (0x6f87_b0e8, 0x6f87_b0ef, "3950", "槽带 0 恢复"),
    ];
    assert_eq!(SLOT_STATE_OPS.len(), rows.len(), "十站命名表行数");
    for (i, (load, call, callee_tail, op_frag)) in rows.iter().enumerate() {
        let op = &SLOT_STATE_OPS[i];
        assert_eq!(
            (op.load_station, op.call_station),
            (*load, *call),
            "§3 第 {i} 行站序"
        );
        let line = line_with(sec3, &format!("0x{load:x} "));
        // §3 站表 call 站记短 hex（ab97 形＝0x6f87ab97 尾 16 位）
        assert!(
            line.contains(&format!("{:x}", call & 0xffff)),
            "§3 行 {i} call 站短 hex: {line}"
        );
        assert!(line.contains(*callee_tail), "§3 行 {i} callee 尾号: {line}");
        assert!(line.contains(*op_frag), "§3 行 {i} op 语义原句: {line}");
        assert!(
            op.op.contains(*op_frag),
            "产品 op {i} 承载语义碎片: {}",
            op.op
        );
    }
    // slot3 拷贝链（§1.2：slot2 三行→slot3＝保存的基 A 阵复制＋push 栈参站）
    let sec12 = section(&p, "1.2 槽 3 工作阵拷贝链", "1.3 槽 5");
    let copy_rows = [
        (0x6f87_abc6u32, "0x6fbf171c", 0x6f87_abd5u32, "0x6fbf174c"),
        (0x6f87_abe2, "0x6fbf172c", 0x6f87_abea, "0x6fbf175c"),
        (0x6f87_abf2, "0x6fbf173c", 0x6f87_abfa, "0x6fbf176c"),
    ];
    assert_eq!(SLOT3_COPY_ROWS.len(), 3);
    for (i, (ld, src_slot, wr, dst_slot)) in copy_rows.iter().enumerate() {
        assert_eq!(
            (SLOT3_COPY_ROWS[i].0, SLOT3_COPY_ROWS[i].1),
            (*ld, *wr),
            "拷贝链第 {i} 行站序"
        );
        let l1 = line_with(sec12, &format!("0x{ld:x} "));
        assert!(l1.contains(src_slot), "拷贝链 {ld:x} 载入 {src_slot}: {l1}");
        let l2 = line_with(sec12, &format!("0x{wr:x} "));
        assert!(l2.contains(dst_slot), "拷贝链 {wr:x} 写 {dst_slot}: {l2}");
    }
    let push = line_with(sec12, "0x6f87abdd ");
    assert!(push.contains("push 0x6fbf174c"), "slot3 栈参 push: {push}");
    assert_eq!(ST_SLOT3_M_PUSH, 0x6f87_abdd, "FUN_6f1aa530 栈参 m 站");
    // slot5 平移阵装配链（§1.3：除数门→相位除/取负→slot0 拷贝→b041 累加→b04d 卸载）
    let sec13 = section(&p, "1.3 槽 5 平移阵装配链", "1.4 恢复卸载段");
    for (st, frag) in [
        (
            ST_TEX_DIVISOR_UCOMISS,
            "ucomiss xmm0, dword ptr [0x6f950d84]",
        ),
        (ST_TEX_DIVISOR_SUBST_1, "movss xmm0, dword ptr [0x6f950d8c]"),
        (ST_TEX_PHASE_LOAD, "movss xmm1, dword ptr [esi + 0x7c]"),
        (ST_TEX_PHASE_DIV, "divss xmm1, xmm0"),
        (ST_TEX_V_CLEAR_Z, "mov dword ptr [esp + 0x44], 0"),
        (ST_TEX_V_CLEAR_PAD, "mov dword ptr [esp + 0x48], 0"),
        (ST_TEX_PHASE_NEG, "xorps xmm1, xmmword ptr [0x6f95a590]"),
        (ST_TEX_PHASE_STORE, "movss dword ptr [esp + 0x40], xmm1"),
    ] {
        let line = line_with(sec13, &format!("0x{st:x} "));
        assert!(
            line.contains(frag),
            "§1.3 站 0x{st:x} 应含「{frag}」: {line}"
        );
    }
    let call = line_with(sec13, "0x6f87b041 ");
    assert!(call.contains("call 0x6f1ab2d0"), "平移列累加调用站: {call}");
    assert_eq!(TEX_TRANSLATE_V_BUF, 0x3c, "平移向量 v=&[esp+0x3c]");
    // 恒等装卸五站（既有 IDENTITY_BASIS_OPS）与十站表 call 站对合（恢复三站同址）
    for op in IDENTITY_BASIS_OPS.iter() {
        assert!(
            SLOT_STATE_OPS.iter().any(|s| s.call_station == op.station),
            "恒等站 0x{:x} 在十站命名表中",
            op.station
        );
    }
    // STRIP_BODY_STATIONS 序对合：十站 call 站全部在 25 站序内
    for op in SLOT_STATE_OPS.iter() {
        assert!(
            STRIP_BODY_STATIONS
                .iter()
                .any(|st| st.station == op.call_station),
            "十站 call 站 0x{:x} 在 25 站序内",
            op.call_station
        );
    }
}

// ── E13i sqrt 调用语境＋条带 quad 半宽基（EV3 §D 机械对拍；向量＝python f32 独立预推） ──

#[test]
fn sqrt_context_half_width_e13i() {
    let p = load_summary_lf(SUM_P);
    // thunk 普查勘正（§4.1 机械计数；档面「150 站」＝转录笔误候选→勘正候选登记）
    let census = line_with(&p, "4.1 thunk E8 全库 caller 普查");
    assert!(
        census.contains("173 站"),
        "thunk 普查计数＝摘要机械值: {census}"
    );
    assert!(census.contains("条带体内恰 1 站"), "条带体内恰 1: {census}");
    // 常量位型钉（§4 [pin]）
    let mask = line_with(&p, "[pin] 0x6f95a590");
    assert!(
        mask.contains("00000080000000800000008000000080"),
        "−0.0×4 lane mask: {mask}"
    );
    let p255 = line_with(&p, "[pin] 0x6f956ab0");
    assert!(
        p255.contains("00007f43"),
        "255.0f（SetLightningColor 打包）: {p255}"
    );
    // 语境站机械钉（§4.2 [0x6f87acb1, 0x6f87ada8)；节切片防节标题同址撞线）
    let sec42 = section(&p, "4.2 调用语境", "== §5");
    for (st, frag) in [
        (0x6f87_acb1u32, "push ebx"),
        (0x6f87_acc7, "subss xmm2, xmm0"),
        (0x6f87_acd7, "subss xmm0, xmm1"),
        (0x6f87_aced, "xorps xmm0, xmmword ptr [0x6f95a590]"),
        (0x6f87_ad08, "addss xmm1, xmm0"),
        (0x6f87_ad10, "cvtps2pd xmm0, xmm1"),
        (0x6f87_ad13, "call 0x6f771f7a"),
        (0x6f87_ad24, "cvtsd2ss xmm0, xmm0"),
        (0x6f87_ad28, "comiss xmm0, dword ptr [0x6f956678]"),
        (0x6f87_ad2f, "jbe 0x6f87ad52"),
        (0x6f87_ad39, "divss xmm6, xmm0"),
        (0x6f87_ad44, "mulss xmm6, dword ptr [0x6f950d84]"),
        (0x6f87_ad52, "movss xmm6, dword ptr [esp + 0x28]"),
        (0x6f87_ad58, "movss xmm0, dword ptr [edi + 0x1c]"),
    ] {
        let line = line_with(sec42, &format!("0x{st:x} "));
        assert!(
            line.contains(frag),
            "§4.2 站 0x{st:x} 应含「{frag}」: {line}"
        );
    }
    // 产品锚
    assert_eq!(STRIP_SQRT_STATION, 0x6f87_ad13);
    assert_eq!(SQRT_IAT_SLOT, 0x6f94_e424);
    assert_eq!(SQRT_CONTEXT_BEGIN, 0x6f87_acb1);
    assert_eq!(SQRT_CONTEXT_END, 0x6f87_ada8);
    assert_eq!(ADDR_SQRT_GUARD_0_001, 0x6f95_6678);
    assert_eq!(ADDR_F32_1_0, 0x6f95_0d8c);
    assert_eq!(ADDR_F32_0_5, 0x6f95_0d88);
    assert_eq!(ADDR_F32_0_0, 0x6f95_0d84);
    assert_eq!(ADDR_F32_255_0, 0x6f95_6ab0);
    assert_eq!(ADDR_NEG_ZERO_MASK, 0x6f95_a590);
    assert_eq!(REC_WIDTH_OFF, 0x1c);
    assert_eq!(
        f32::from_bits(0x3a83_126f),
        0.001,
        "0.001f 位型 6f12833a（LE）"
    );
    // 条带体内 sqrt 站恰 1＝STRIP_BODY_STATIONS seq7（caller 普查对合）
    let seq = STRIP_BODY_STATIONS
        .iter()
        .position(|s| s.callee == FN_SQRT_IAT_THUNK)
        .expect("sqrt 站在 25 站序内");
    assert_eq!(seq, 7, "sqrt 站序位");
    assert_eq!(STRIP_BODY_STATIONS[7].station, STRIP_SQRT_STATION);
    // A1 归一化支：dx=3, dy=4 → len=5.0（f64 域精确）→ n=(3/5f32, −4/5f32, 0)×w
    let (half, len) = strip_quad_half_width(&[0.0, 0.0], &[3.0, 4.0], 2.0);
    assert_eq!(len.to_bits(), 0x40a0_0000, "A1 len=5.0");
    assert_eq!(
        [half[0].to_bits(), half[1].to_bits(), half[2].to_bits()],
        [0x3f99_999a, 0xbfcc_cccd, 0x0000_0000],
        "A1 半宽基位型＝python f32 预推（0.6f/−0.8f/0 ×w=2）"
    );
    // A2 len==守卫（位型相等→comiss ZF→jbe 退化支＝原始 dx、−0.0 符号保留、z=0）
    let guard = f32::from_bits(0x3a83_126f);
    let (half, len) = strip_quad_half_width(&[0.0, 0.0], &[guard, 0.0], 2.0);
    assert_eq!(
        len.to_bits(),
        0x3a83_126f,
        "A2 len 位型＝守卫位型（sqrt(f64) 回 f32 恒等）"
    );
    assert_eq!(
        [half[0].to_bits(), half[1].to_bits(), half[2].to_bits()],
        [0x3b03_126f, 0x8000_0000, 0x0000_0000],
        "A2 退化支位型＝原始 0.001f×2／−0.0（xorps 符号保留）/＋0.0"
    );
    // A3 NaN len（comiss 无序→CF|ZF→jbe 退化支＝z 保持 0、x 保持原始 dx 非归一化 NaN）
    let (half, len) = strip_quad_half_width(&[0.0, f32::NAN], &[3.0, 4.0], 2.0);
    assert!(len.is_nan(), "A3 len＝NaN 透传");
    assert_eq!(
        half[0].to_bits(),
        0x40c0_0000,
        "A3 半宽 x＝原始 dx×w＝6.0（退化支非归一化）"
    );
    assert!(half[1].is_nan(), "A3 −dy＝NaN 透传");
    assert_eq!(
        half[2].to_bits(),
        0,
        "A3 z＝0（退化支 [esp+0x28] 存值，非 NaN）"
    );
}

// ── E13j 状态带 callee op 谱（EV3 §E 机械对拍；GL 面归设备带不接线） ──

#[test]
fn state_band_op_spectrum_e13j() {
    let p = load_summary_lf(SUM_P);
    // wrapper 统一形（§5.1）：push 实参→mov ecx,[0x6fbc5420]→直呼→ret
    assert_eq!(ADDR_DEVICE_SINGLETON, 0x6fbc_5420);
    assert!(
        p.contains("0x6f0e3ad1  mov ecx, dword ptr [0x6fbc5420]"),
        "基 B wrapper 单例装载"
    );
    assert!(p.contains("0x6f0e3ad7  call 0x6f0e73c0"), "基 B 直呼体");
    assert!(p.contains("0x6f0e3a07  call 0x6f0e7340"), "基 A 直呼体");
    assert!(p.contains("0x6f0e39f8  call 0x6f0e7260"), "槽带直呼体");
    // 直呼保存体三件（§5.1）
    assert!(
        p.contains("0x6f0e73c3  movdqu xmm0, xmmword ptr [ecx + 0x16c]"),
        "基 B 保存体 ctx+0x16c"
    );
    assert_eq!(FN_BASE_B_SAVE_BODY, 0x6f0e_73c0);
    assert!(
        p.contains("0x6f0e7343  movdqu xmm0, xmmword ptr [ecx + 0x13c]"),
        "基 A 保存体 ctx+0x13c"
    );
    assert_eq!(FN_BASE_A_SAVE_BODY, 0x6f0e_7340);
    let band = line_with(&p, "0x6f0e7269  shl eax, 6");
    assert!(!band.is_empty(), "槽带保存体 idx·64B 步长: {band}");
    assert!(
        p.contains("0x6f0e726c  movss xmm0, dword ptr [eax + ecx + 0x1a4]"),
        "槽带保存体基址 ctx+0x1a4"
    );
    assert_eq!(FN_BAND_SAVE_BODY, 0x6f0e_7260);
    assert_eq!(DEVICE_MATRIX_BAND_BASE_OFF, 0x1a4);
    assert_eq!(
        DEVICE_MATRIX_BAND_STRIDE, 0x40,
        "0x40B/槽（shl 6）＝EV3 §E 新录谱"
    );
    // 尾段 vt 槽谱（§5.2 派发偏移全集）逐行机械对合；基 A/B/槽带三 wrapper
    // 派发行＝EV2 摘要在档（SUM_O），其余在 SUM_P
    let o = load_summary_lf(SUM_O);
    for (off, wrapper, frag, src) in [
        (0x50u32, 0x6f0e_3970u32, "call dword ptr [eax + 0x50]", true),
        (0x54, 0x6f0e_39e0, "call dword ptr [eax + 0x54]", true),
        (0x5c, 0x6f0e_3950, "call dword ptr [eax + 0x5c]", true),
        (0x60, 0x6f0e_38e0, "call dword ptr [eax + 0x60]", false),
        (0x64, 0x6f0e_38d0, "call dword ptr [eax + 0x64]", false),
        (0x68, 0x6f0e_35b0, "call dword ptr [ebx + 0x68]", false),
        (0x6c, 0x6f0e_3550, "call dword ptr [eax + 0x6c]", false),
        (0x70, 0x6f0e_3540, "jmp dword ptr [eax + 0x70]", false),
        (0x74, 0x6f0e_3640, "jmp dword ptr [eax + 0x74]", false),
        (0x78, 0x6f0e_3670, "jmp dword ptr [eax + 0x78]", false),
        (0x98, 0x6f0e_34b0, "call dword ptr [eax + 0x98]", false),
    ] {
        let body = if src { &o } else { &p };
        assert!(
            body.contains(frag),
            "vt+{off:#x} 派发行「{frag}」在{}摘要",
            if src { " EV2" } else { " §5.2" }
        );
        let row = DEVICE_VT_OP_SPECTRUM
            .iter()
            .find(|(x, _)| *x == off)
            .unwrap_or_else(|| panic!("vt+{off:#x} 在产品槽谱"));
        assert_eq!(row.1, wrapper, "vt+{off:#x} wrapper 一致");
    }
    assert_eq!(DEVICE_VT_OP_SPECTRUM.len(), 11, "vt 槽谱全集 11 槽");
    // 双提交计数器（A=35b0 inc/3670 dec；B=3550 inc/3640 dec；3540 无计数器＝勘正）
    assert_eq!(ADDR_SUBMIT_COUNTER_A, 0x6fbc_543c);
    assert_eq!(ADDR_SUBMIT_COUNTER_B, 0x6fbc_5440);
    assert!(
        p.contains("0x6f0e35b6  inc dword ptr [0x6fbc543c]"),
        "35b0 自增 A"
    );
    assert!(
        p.contains("0x6f0e3676  dec dword ptr [0x6fbc543c]"),
        "3670 自减 A"
    );
    assert!(
        p.contains("0x6f0e3553  inc dword ptr [0x6fbc5440]"),
        "3550 自增 B"
    );
    assert!(
        p.contains("0x6f0e3646  dec dword ptr [0x6fbc5440]"),
        "3640 自减 B"
    );
    let s3540 = section(
        &p,
        "FUN_6f0e3540 [0x6f0e3540, 0x6f0e354b) 全转录",
        "FUN_6f0e3640",
    );
    assert!(
        !s3540.contains("0x6fbc543c") && !s3540.contains("0x6fbc5440"),
        "3540 无计数器站（逐字节钉勘正）: {s3540}"
    );
    // 尾跳目标＋通道缓存核/脏队列/弹回体（§5.2 尾跳与 doc §E 事实句）
    assert!(
        p.contains("0x6f0e36d6  jmp 0x6f0e63d0"),
        "36d0 尾跳容器尾插体"
    );
    assert!(p.contains("0x6f0e36c6  jmp 0x6f0e6250"), "36c0 尾跳弹回体");
    assert!(
        p.contains("0x6f0e3722  call 0x6f0e6530"),
        "3710 通道缓存值设定核"
    );
    assert_eq!(FN_CONTAINER_PUSHBACK_BODY, 0x6f0e_63d0);
    assert_eq!(FN_STATE_POP_BODY, 0x6f0e_6250);
    assert_eq!(FN_CHANNEL_CACHE_SET, 0x6f0e_6530);
    assert_eq!(DEVICE_CHANNEL_CACHE_OFF, 0x52c);
    assert_eq!(FN_DIRTY_PENDING_ENQUEUE, 0x6f0e_53e0);
    assert_eq!(FN_DRAW_SUBMIT_WRAPPER, 0x6f0e_35b0);
    assert_eq!(FN_TRIPLE_OP_WRAPPER, 0x6f0e_3520);
    // doc §E 事实句钉（GL 面不越证）
    let doc = load_summary_lf(DOC_E0313);
    for frag in [
        "通道缓存值设定核",
        "脏标记＋延迟待提交队列",
        "状态弹回遍历体",
        "设备矩阵槽带谱新录：0x40B/槽，基址 ctx+0x1a4",
        "栈参 5 项零归一（cmove 0）后 vt+0x68 派发",
        "通道 1＝[rec+0x3b] alpha<<24／通道 2＝[rec+0x38] 全色",
    ] {
        assert!(doc.contains(frag), "EV3 §E 事实「{frag}」在详情档");
    }
    // 尾段 op 序命名表＝STRIP_BODY_STATIONS seq 12..21 逐站对合
    assert_eq!(TAIL_OP_SEQUENCE.len(), 10, "尾段 op 序十站");
    for (i, (st, op)) in TAIL_OP_SEQUENCE.iter().enumerate() {
        let row = &STRIP_BODY_STATIONS[12 + i];
        assert_eq!(row.station, *st, "尾段 op {i} 站址＝seq {} 对合", 12 + i);
        assert!(!op.is_empty(), "尾段 op {i} 语义非空");
    }
}

// ── E13k LightningColor ARGB 域名＋全生命周期（EV3 §6/§F 机械对拍） ──

#[test]
fn lightning_color_domain_e13k() {
    let p = load_summary_lf(SUM_P);
    // §6.1 寄存器基址 +0x38/+0x3b 站恰 10（去重站址；host 12 行＝a74c/c7ef 双宿主）
    let sec = section(&p, "6.1 闪电域", "6.2");
    let mut stations: Vec<u32> = Vec::new();
    for l in sec.lines() {
        if let Some(rest) = l.strip_prefix("    host=0x") {
            if let Some(tok) = rest.split_whitespace().nth(1) {
                let v = u32_from_hex(tok);
                if !stations.contains(&v) {
                    stations.push(v);
                }
            }
        }
    }
    assert_eq!(
        stations,
        vec![
            0x6f87_9f04,
            0x6f87_a3c0,
            0x6f87_a736,
            0x6f87_a74c,
            0x6f87_b057,
            0x6f87_b06d,
            0x6f87_b1d6,
            0x6f87_b1ef,
            0x6f87_b878,
            0x6f87_c7ef,
        ],
        "+0x38/+0x3b 站恰 10（去重站址＝生命周期收口）"
    );
    // 尾段消费位型（A 字节→通道 1／全色→通道 2）
    let b057 = line_with(&p, "0x6f87b057 ");
    assert!(
        b057.contains("movzx eax, byte ptr [esi + 0x3b]"),
        "A 字节消费站: {b057}"
    );
    let b06d = line_with(&p, "0x6f87b06d ");
    assert!(
        b06d.contains("mov eax, dword ptr [esi + 0x38]"),
        "全色消费站: {b06d}"
    );
    // doc §F 定谳句
    let doc = load_summary_lf(DOC_E0313);
    for frag in [
        "域名定谳＝[rec+0x38]＝LightningColor（ARGB 打包 dword，A=最高字节 +0x3b）",
        "A<<24|R<<16|G<<8|B",
        "条带体尾段消费（b057 `movzx eax,byte [esi+0x3b]`＝A 字节→通道 1；b06d `mov eax,[esi+0x38]`＝全色→通道 2）",
        "置色不置脏维持 EV3 口径",
        "闪电记录/管理器无类名 RTTI（记录 ctor 头 `mov dword [esi],0`＝零 vt 写＝非多态形态对合）",
    ] {
        assert!(doc.contains(frag), "EV3 §F 事实「{frag}」在详情档");
    }
    // 产品锚（lightning.rs E13k 块＝注记面常量）
    assert_eq!(ST_STRIP_COLOR_ALPHA_BYTE, 0x6f87_b057);
    assert_eq!(ST_STRIP_COLOR_FULL, 0x6f87_b06d);
    assert_eq!(FN_COLOR_GETTER_REC, 0x6f87_a730);
    assert_eq!(FN_COLOR_GETTER_INDEXED, 0x6f87_a740);
    assert_eq!(FN_COLOR_SETTER_REC, 0x6f87_b1d0);
    assert_eq!(FN_COLOR_SETTER_INDEXED, 0x6f87_b1e0);
    // A=最高字节语义对合（packing A<<24：byte +0x3b=LE 高字节）＋无钳制打包复钉
    // (r,g,b,a)=(0.5,1.0,0.0,2.0)→cvttss2si(c×255)&0xff＝{0x7F,0xFF,0x00,0xFE}
    let packed = war3::world_runtime::fx_env::pack_argb_unclamped_f32(0.5, 1.0, 0.0, 2.0);
    assert_eq!(
        packed,
        (0xFEu32 << 24) | (0x7F << 16) | (0xFF << 8) | 0x00,
        "无钳制 packing＝A<<24|R<<16|G<<8|B（a=2.0 截断 510&0xff=0xFE 不钳）"
    );
}

// ── E13l 全局噪声向量容器＋惰初始化析构登记勘正＋混合环（EV3 §2/§B 机械对拍） ──

#[test]
fn noise_container_and_mix_ring_e13l() {
    let p = load_summary_lf(SUM_P);
    // §2.1 惰初始化块 [0x6f87b558, 0x6f87b59b) 机械钉（勘正核心＝清零站在一次性支内）
    let zero = line_with(&p, "0x6f87b589 ");
    assert!(
        zero.contains("mov dword ptr [0x6fbf16b0], 0"),
        "容器清零站: {zero}"
    );
    for (st, frag) in [
        (0x6f87b558u32, "mov dword ptr [esi + 0x48], 0"),
        (0x6f87b55f, "mov eax, dword ptr [0x6fbf16b4]"),
        (0x6f87b564, "test al, 1"),
        (0x6f87b566, "jne 0x6f87b59b"),
        (0x6f87b568, "or eax, 1"),
        (0x6f87b575, "push 0x6f94dd30"),
        (0x6f87b593, "call 0x6f77121f"),
    ] {
        let line = line_with(&p, &format!("0x{st:x} "));
        assert!(
            line.contains(frag),
            "§2.1 站 0x{st:x} 应含「{frag}」: {line}"
        );
    }
    // atexit 释放器 FUN_6f94dd30 25B（§2.2）＋Storm 型化释放＋TD 钉
    for (st, frag) in [
        (0x6f94dd30u32, "mov eax, dword ptr [0x6fbf16b0]"),
        (0x6f94dd37, "je 0x6f94dd48"),
        (0x6f94dd3d, "push 0x6fb7df54"),
        (0x6f94dd43, "call 0x6f1205ce"),
    ] {
        let line = line_with(&p, &format!("0x{st:x} "));
        assert!(
            line.contains(frag),
            "§2.2 站 0x{st:x} 应含「{frag}」: {line}"
        );
    }
    let td = line_with(&p, "[pin] TD 名串 0x6fb7df54");
    assert!(
        td.contains(".?AVC3Vector@NTempest@@"),
        "Storm 型描述符名串: {td}"
    );
    // 混合环（§2.3）：0.75/0.25 常量源＋buf＝[0x6fbf16b0] 数据指针＋12B/段步进
    let c75 = line_with(&p, "0x6f87b5c1 ");
    assert!(c75.contains("0x6f9654a0"), "rec 权重 0.75f 源: {c75}");
    let c25 = line_with(&p, "0x6f87b5b4 ");
    assert!(c25.contains("0x6f9517a0"), "buf 权重 0.25f 源: {c25}");
    let bufr = line_with(&p, "0x6f87b5d0 ");
    assert!(
        bufr.contains("mov eax, dword ptr [0x6fbf16b0]"),
        "buf＝容器数据指针读站: {bufr}"
    );
    let recp = line_with(&p, "0x6f87b5d5 ");
    assert!(
        recp.contains("mov ecx, dword ptr [esi + 0x54]"),
        "rec 生成点向量 [rec+0x54]: {recp}"
    );
    let step = line_with(&p, "0x6f87b632 ");
    assert!(step.contains("add edx, 0xc"), "12B/段步进: {step}");
    // 容器三 dword 全镜像站普查（§2.5）：16a8 恰 2／16b0 恰 3／16b4 恰 2
    let v = line_with(&p, "VEC_16A8");
    assert_eq!(v.matches(".text@").count(), 2, "16a8 两站: {v}");
    let b = line_with(&p, "BUF_16B0");
    assert_eq!(
        b.matches(".text@").count(),
        3,
        "16b0 三站（含释放器体）: {b}"
    );
    let g = line_with(&p, "GATE_16B4");
    assert_eq!(g.matches(".text@").count(), 2, "16b4 两站: {g}");
    // doc §B 定谳句（EV2「每帧体清」读法勘正）
    let doc = load_summary_lf(DOC_E0313);
    for frag in [
        "＝CRT atexit 进程级一次性析构登记＋容器三 dword 首用清零",
        "EV2 §2.3「每帧体清 [0x6fbf16b0]」读法勘正＝清零站 0x6f87b589 在一次性支内（门已置位后永不再执行）",
        "buf＝[0x6fbf16b0] 容器数据指针",
        "填充方＝几何生成核 FUN_6f87a410（每帧体 b59e `mov ecx,esi`＋b5a0 `push 0x6fbf16a8`＋b5a6 call＝每记录重填",
    ] {
        assert!(doc.contains(frag), "EV3 §B 事实「{frag}」在详情档");
    }
    // 产品锚（lightning.rs E13l 块＝注记面常量；行为面零改动＝blend/advance 既有套件承载）
    assert_eq!(ADDR_NOISE_CONTAINER, 0x6fbf_16a8);
    assert_eq!(ADDR_NOISE_CONTAINER_BUF, 0x6fbf_16b0);
    assert_eq!(ADDR_NOISE_LAZY_GATE, 0x6fbf_16b4);
    assert_eq!(ST_NOISE_CONTAINER_ZERO, 0x6f87_b589);
    assert_eq!(FN_NOISE_ATEXIT_RELEASER, 0x6f94_dd30);
    assert_eq!(ADDR_TD_C3VECTOR_NAME, 0x6fb7_df54);
    assert_eq!(ADDR_MIX_CONST_REC_075, 0x6f96_54a0);
    assert_eq!(ADDR_MIX_CONST_BUF_025, 0x6f95_17a0);
    assert_eq!(MIX_RING_BEGIN, 0x6f87_b5d0);
    assert_eq!(MIX_RING_END, 0x6f87_b640);
}

// ── E13m 宽度域 SLK 装填链＋死站登记（EV4 §1 机械对拍） ──

#[test]
fn width_domain_slk_chain_e13m() {
    let q = load_summary_lf(SUM_Q);
    // §1.1 记录域写站普查恰 2（a3ad/b398；[esp+0x1c] 栈槽两站不计）
    let write = line_with(&q, "0x6f87a3ad  f30f11401c");
    assert!(
        write.contains("movss dword ptr [eax + 0x1c], xmm0"),
        "★写站行: {write}"
    );
    assert!(q.contains("0x6f87b398  f30f11411c"), "死站写站行在普查");
    assert!(q.contains("线性解码指令数=1982"), "带内解码计数行");
    // §1.3 创建体装填段站表逐 pin（站序＝AvgSegLen→Width→color→NoiseScale→TexCoordScale→Duration）
    for (key, bytes, tag) in [
        ("[pin] 0x6f87a396 = ", "f30f114018", "AvgSegLen 装载"),
        ("[pin] 0x6f87a39b = ", "f30f104514", "Width 装载"),
        ("[pin] 0x6f87a3a0 = ", "c7404801000000", "置脏站三"),
        ("[pin] 0x6f87a3ad = ", "f30f11401c", "★Width 写站"),
        ("[pin] 0x6f87a3c0 = ", "894138", "color"),
        ("[pin] 0x6f87a3c9 = ", "f30f11403c", "NoiseScale"),
        ("[pin] 0x6f87a3d9 = ", "f30f114040", "TexCoordScale"),
        ("[pin] 0x6f87a3e9 = ", "f30f114144", "Duration"),
        ("[pin] 0x6f87a365 = ", "c7414801000000", "置脏站一"),
        ("[pin] 0x6f87a389 = ", "c7414801000000", "置脏站二"),
    ] {
        let line = line_with(&q, key);
        assert!(line.contains(bytes), "{tag} {key}: {line}");
    }
    assert!(q.contains("[ebp+0x14]=Width"), "创建体栈参映射行");
    // §1.4 创建壳＋§1.5 AddLightningEx 层压栈序
    let shell_load = line_with(&q, "[pin] 0x6f76d477 = ");
    assert!(
        shell_load.contains("f30f104514"),
        "壳读 Width＝[ebp+0xc]: {shell_load}"
    );
    let shell_store = line_with(&q, "[pin] 0x6f76d47c = ");
    assert!(
        shell_store.contains("f30f11442404"),
        "壳存 [esp+4]＝创建体 [ebp+0x14]: {shell_store}"
    );
    let shell_call = line_with(&q, "[pin] 0x6f76d4a5 = ");
    assert!(
        shell_call.contains("e846cd1000"),
        "壳 call 创建体: {shell_call}"
    );
    assert!(
        q.contains("壳 caller 全谱：['E8∈0x6f7646a8']"),
        "壳 caller 恰 1"
    );
    let row_load = line_with(&q, "[pin] 0x6f764693 = ");
    assert!(
        row_load.contains("f30f104624"),
        "层 Width←[row+0x24]（SLK 列源）: {row_load}"
    );
    let reg = line_with(&q, "[pin] 0x6f76462d = ");
    assert!(reg.contains("b930e0be6f"), "行注册表 0x6fbee030: {reg}");
    let layer_call = line_with(&q, "[pin] 0x6f7646a8 = ");
    assert!(
        layer_call.contains("e8a38d0000"),
        "层 call 创建壳: {layer_call}"
    );
    assert!(q.contains("行有效门＝[row+0x54]≠0"), "行有效门");
    // 压栈序（§1.5 压栈站 pin 序 Duration→TexCoordScale→NoiseScale→Width→AvgSegLen
    // ＋详情档 §A 压栈序句）
    let dur = line_with(&q, "[pin] 0x6f76465f = ");
    assert!(
        dur.contains("f30f104634") && dur.contains("Duration"),
        "压栈 Duration pin: {dur}"
    );
    let tcs = line_with(&q, "[pin] 0x6f764676 = ");
    assert!(
        tcs.contains("f30f104630") && tcs.contains("TexCoordScale"),
        "压栈 TexCoordScale pin: {tcs}"
    );
    let ns = line_with(&q, "[pin] 0x6f764681 = ");
    assert!(
        ns.contains("f30f10462c") && ns.contains("NoiseScale"),
        "压栈 NoiseScale pin: {ns}"
    );
    let asl = line_with(&q, "[pin] 0x6f76469e = ");
    assert!(
        asl.contains("f30f104620") && asl.contains("AvgSegLen"),
        "压栈 AvgSegLen pin: {asl}"
    );
    let doc = load_summary_lf(DOC_E0313);
    let order = line_with(
        &doc,
        "压栈序＝Duration(0x6f76465f)→TexCoordScale(676)→NoiseScale(681)",
    );
    assert!(
        order.contains("Width(693)") && order.contains("AvgSegLen(69e)"),
        "压栈序（详情档 §A）: {order}"
    );
    // §1.2 死站全转录＋三通道零引用＋置脏对合
    let dead = line_with(&q, "E8+E9 caller 全谱：0 站");
    assert!(
        dead.contains("全六段 dword 绝对引用：0 站") && dead.contains("死站"),
        "死站三通道判定: {dead}"
    );
    assert!(
        q.contains("对合：AvgSegLen setter FUN_6f87b1b0 自带置脏站 0x6f87b1bd"),
        "死站无置脏对合行"
    );
    // §1.6 定谳句（SLK 域＋创建期定死三通道）
    assert!(
        q.contains("MoveLightning 族（FUN_6f87a7f0）零 +0x1c 写站＝移线不动宽度"),
        "定谳：MoveLightning 零写站"
    );
    assert!(
        q.contains("JASS native 表零 Width 写入口"),
        "定谳：JASS 零入口"
    );
    assert!(
        q.contains("FUN_6f87b390 setter＝死站（零引用）"),
        "定谳：死站"
    );
    // 产品锚（lightning.rs E13m 块）
    assert_eq!(ST_WIDTH_WRITE_CREATE, 0x6f87_a3ad, "创建体写站");
    assert_eq!(ST_WIDTH_LOAD_CREATE, 0x6f87_a39b, "创建体装载站");
    assert_eq!(FN_ADD_LIGHTNING_EX_LAYER, 0x6f76_4610, "AddLightningEx 层");
    assert_eq!(ST_ROW_WIDTH_LOAD, 0x6f76_4693, "层压栈站");
    assert_eq!(ADDR_CLIGHTNING_ROW_TABLE, 0x6fbee_030, "行注册表");
    assert_eq!(FN_WIDTH_SHELL, 0x6f76_d450, "创建壳");
    assert_eq!(ST_SHELL_WIDTH_LOAD, 0x6f76_d477, "壳读站");
    assert_eq!(FN_WIDTH_SETTER_DEAD, 0x6f87_b390, "死站 setter 常量");
    // 产品行为对拍：SLK 行→add_lightning_ex 装填 width＝SLK 域链承载；Move 零触碰（创建期定死）
    let mut mgr = LightningManager::new();
    mgr.table.insert_row(LightningDataRow {
        name: "W4PIN".to_string(),
        comment: String::new(),
        dir: String::new(),
        file: String::new(),
        texture_path: None,
        avg_seg_len: 20.0,
        width: 3.5,
        color: 0xFF80_4020,
        noise_scale: 0.5,
        tex_coord_scale: 2.0,
        duration: 3.0,
        valid: true,
    });
    let h = mgr.add_lightning_ex(
        Some("W4PIN"),
        false,
        10.0,
        20.0,
        1.0,
        110.0,
        120.0,
        1.0,
        |_, _| true,
    );
    assert!(h > 0, "建线成功");
    let rec = mgr.get(h).expect("取记录");
    assert_eq!(
        rec.width.to_bits(),
        3.5f32.to_bits(),
        "row.width 装填＝SLK Width 列→row+0x24→创建体 a3ad 链产品承载"
    );
    let before = rec.width.to_bits();
    assert!(
        mgr.move_lightning_ex(h, false, 0.0, 0.0, 0.0, 50.0, 0.0, 0.0, |_, _| true),
        "移线成功"
    );
    assert_eq!(
        mgr.get(h).unwrap().width.to_bits(),
        before,
        "MoveLightning 族零 +0x1c 写站＝移线不动宽度（创建期定死）"
    );
}

// ── E13n slot5 除数门真值表＋装配段转录（EV4 §2 机械对拍；向量＝python f32 独立预推） ──

#[test]
fn slot5_divisor_gate_truth_table_e13n() {
    let q = load_summary_lf(SUM_Q);
    // §2.1 装配段站钉（EV3 §1.3 既有八站＋本窗 lahf/test/jp 三站＋恒等拷贝三行）
    for (st, frag) in [
        (
            ST_TEX_DIVISOR_UCOMISS,
            "ucomiss xmm0, dword ptr [0x6f950d84]",
        ),
        (ST_TEX_DIVISOR_LAHF, "lahf"),
        (ST_TEX_DIVISOR_TEST44, "test ah, 0x44"),
        (ST_TEX_DIVISOR_JP, "jp 0x6f87afe1"),
        (ST_TEX_DIVISOR_SUBST_1, "movss xmm0, dword ptr [0x6f950d8c]"),
        (ST_TEX_PHASE_LOAD, "movss xmm1, dword ptr [esi + 0x7c]"),
        (ST_TEX_PHASE_DIV, "divss xmm1, xmm0"),
    ] {
        let line = line_with(&q, &format!("0x{st:x} "));
        assert!(
            line.contains(frag),
            "§2.1 站 0x{st:x} 应含「{frag}」: {line}"
        );
    }
    // slot5←slot0 恒等三行 movdqu（源/装载站/存储站/目标行）
    assert_eq!(SLOT5_IDENT_COPY_ROWS.len(), 3, "恒等拷贝三行");
    for (src, ld, wr, dst) in SLOT5_IDENT_COPY_ROWS {
        let l1 = line_with(&q, &format!("0x{ld:x} "));
        assert!(
            l1.contains(&format!("movdqu xmm0, xmmword ptr [0x{src:x}]")),
            "拷贝装载 0x{ld:x}←0x{src:x}: {l1}"
        );
        let l2 = line_with(&q, &format!("0x{wr:x} "));
        assert!(
            l2.contains(&format!("movdqu xmmword ptr [0x{dst:x}], xmm0")),
            "拷贝存储 0x{wr:x}→0x{dst:x}: {l2}"
        );
    }
    // §2.2 真值表五行（机械推导逐 outcome 行原文在档）
    for row in [
        "+1.0f(有序>)     ZF=0 PF=0 CF=0 → AH&0x44=0x00(popcount 0) → jp 取 → 保原值(=1)",
        "-1.0f(有序<)     ZF=0 PF=0 CF=1 → AH&0x44=0x00(popcount 0) → jp 取 → 保原值(=-1)",
        "+0.0f(有序=)     ZF=1 PF=0 CF=0 → AH&0x44=0x40(popcount 1) → jp 不取 → 替换 1.0f",
        "-0.0f(有序=)     ZF=1 PF=0 CF=0 → AH&0x44=0x40(popcount 1) → jp 不取 → 替换 1.0f",
        "NaN(无序)        ZF=1 PF=1 CF=1 → AH&0x44=0x44(popcount 2) → jp 取 → 保原值(=nan)",
    ] {
        assert!(q.contains(row), "真值表行「{row}」在 §2.2");
    }
    // 定谳句＋勘正采纳句（EV3 §A 压缩记法对有序非零两支读反）
    assert!(
        q.contains(
            "定谳＝den=(TexCoordScale==±0.0f)?1.0f:TexCoordScale（C 比较语义：NaN==0 为假⇒保 NaN）"
        ),
        "真值表定谳句"
    );
    assert!(q.contains("有序非零两支读反"), "勘正采纳句");
    // §2.3 v 载体勘正精化（v≡start 出参缓冲就地改写）
    assert!(
        q.contains("v≡start 出参缓冲 [esp+0x3c]（EV2 §B 分派协议 edx=&[esp+0x3c]）"),
        "v 载体精化句"
    );
    assert_eq!(TEX_TRANSLATE_V_BUF, 0x3c, "v 缓冲基（既有锚对合）");
    // 产品 tex_divisor 五 outcome 位型（python f32 独立预推，期望值不取自实现输出）
    assert_eq!(
        tex_divisor(1.0).to_bits(),
        0x3f80_0000,
        "有序>支＝保原值（=1.0f）"
    );
    assert_eq!(
        tex_divisor(-1.0).to_bits(),
        0xbf80_0000,
        "有序<支＝保原值（=-1.0f）"
    );
    assert_eq!(
        tex_divisor(0.0).to_bits(),
        0x3f80_0000,
        "有序等值 +0.0＝替换 1.0f"
    );
    assert_eq!(
        tex_divisor(-0.0).to_bits(),
        0x3f80_0000,
        "有序等值 −0.0＝替换 1.0f"
    );
    assert_eq!(
        tex_divisor(f32::from_bits(0x7fc0_0000)).to_bits(),
        0x7fc0_0000,
        "无序 NaN＝保 NaN（原值透传）"
    );
    assert_eq!(tex_divisor(0.5).to_bits(), 0.5f32.to_bits(), "非零正值透传");
    assert_eq!(
        tex_divisor(-2.0).to_bits(),
        (-2.0f32).to_bits(),
        "非零负值透传"
    );
    // slot5 相位阵装配三向量（python 预推：A1 恒等/A0 零基/A2 非恒等）
    let ident: [f32; 12] = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0];
    let mut s5 = [0.0f32; 12];
    slot5_texture_phase_matrix(&ident, &mut s5, 7.0, 1.0, 0.25);
    assert_eq!(&s5[..9], &ident[..9], "A1 基九元＝slot0 拷贝保持");
    assert_eq!(
        [s5[9].to_bits(), s5[10].to_bits(), s5[11].to_bits()],
        [0x40e0_0000, 0xbe80_0000, 0x0000_0000],
        "A1 平移列位型＝(start.x=7.0, −0.25, 0) python 预推"
    );
    let mut s5 = [0.0f32; 12];
    slot5_texture_phase_matrix(&[0.0; 12], &mut s5, 7.0, 1.0, 0.25);
    assert!(
        s5.iter().all(|&v| v.to_bits() == 0),
        "A0 零基（BSS 未填门）＝平移列全零"
    );
    let m2: [f32; 12] = [
        1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0, 10.0, 11.0, 12.0,
    ];
    let mut s5 = [0.0f32; 12];
    slot5_texture_phase_matrix(&m2, &mut s5, 7.0, 1.0, 0.25);
    assert_eq!(
        [s5[9].to_bits(), s5[10].to_bits(), s5[11].to_bits()],
        [0x4180_0000, 0x41be_0000, 0x41fc_0000],
        "A2 非恒等基位型＝(16.0, 23.75, 31.5) python 预推（j1 先序累加）"
    );
    // 除零守卫传导：TCS=±0 → den=1.0f → 相位=uv_phase/1.0（E9b 步①已清 0 场景之外）
    let mut s5 = [0.0f32; 12];
    slot5_texture_phase_matrix(&ident, &mut s5, 2.0, 0.0, 0.5);
    assert_eq!(s5[9].to_bits(), 2.0f32.to_bits(), "TCS=+0→den=1→x=start.x");
    assert_eq!(
        s5[10].to_bits(),
        0xbf00_0000,
        "TCS=+0→相位=0.5/1.0=0.5→y=−0.5 位型"
    );
    // NaN TCS：相位=0.5/NaN=NaN → v=(x,−NaN,0)；引擎平移累加含 0×NaN 项（恒等阵
    // m[3]=0×v[1] 等）＝三轴全 NaN 传导（IEEE 0×NaN=NaN，引擎 divss/mulss 同域）
    let mut s5 = [0.0f32; 12];
    slot5_texture_phase_matrix(&ident, &mut s5, 2.0, f32::NAN, 0.5);
    assert!(s5[9].is_nan(), "NaN TCS→x＝0×(−NaN)+2.0+0×0＝NaN 传导");
    assert!(s5[10].is_nan(), "NaN TCS→y＝1×(−NaN)＝NaN");
    assert!(s5[11].is_nan(), "NaN TCS→z＝0×(−NaN)+0×0＝NaN 传导");
}

// ── E13o 设备 vt 三表 resolve＋槽体表（EV4 §3 机械对拍） ──

#[test]
fn device_vt_slot_bodies_e13o() {
    let q = load_summary_lf(SUM_Q);
    // §3.1 类层级安装站逐 pin（字节钉）
    for (key, bytes, tag) in [
        ("[pin] 0x6f0e3f09 = ", "c70638d7956f", "基 ctor 写 vt"),
        ("[pin] 0x6f0e80f8 = ", "c7067cd8956f", "D3d 内层站一"),
        ("[pin] 0x6f0e8310 = ", "c7017cd8956f", "D3d 内层站二"),
        ("[pin] 0x6f0e8638 = ", "c70660d9956f", "GL 内层站一"),
        ("[pin] 0x6f0e87c9 = ", "c70660d9956f", "GL 内层站二"),
        ("[pin] 0x6f0e2fbd = ", "890d2054bc6f", "单例安装站"),
        ("[pin] 0x6f0e2fa7 = ", "e804560000", "选择器 1→D3d ctor"),
        ("[pin] 0x6f0e2fb6 = ", "e845590000", "选择器 0→GL ctor"),
    ] {
        let line = line_with(&q, key);
        assert!(line.contains(bytes), "{tag} {key}: {line}");
    }
    assert!(q.contains("0x6f95d93c = 'CGxDeviceD3d"), "池名标签 D3d");
    assert!(q.contains("0x6f95da14 = 'CGxDeviceOpenGL"), "池名标签 GL");
    assert!(
        q.contains("选择器 esi=1⇒D3d / 0⇒GL / 其余⇒复用 [0x6fbc5420] 现有单例"),
        "单例选择器语义句"
    );
    assert!(
        q.contains("基类纯虚槽族（＝0x6f771134 _purecall）：+0x04, +0x24, +0x30, +0x34, +0x38"),
        "纯虚槽族行"
    );
    assert!(q.contains("销毁站：0x6f0e3131/0x6f0e3c50"), "销毁双站行");
    // §3.2 三表槽值 ▲ 行逐行（apply 行＋本窗四槽）
    let apply = line_with(&q, "+0x04     0x6f771134");
    assert!(
        apply.contains("0x6f0ef170") && apply.contains("0x6f0ea310"),
        "apply 行三表值: {apply}"
    );
    for (off, expect) in [
        (
            "+0x64",
            "0x6f0e7030               0x6f0e7030               0x6f0e7030  ▲",
        ),
        (
            "+0x68",
            "0x6f0e5bc0               0x6f0eea50               0x6f0f17a0  ▲",
        ),
        (
            "+0x78",
            "0x6f0e5c50               0x6f0eeea0               0x6f0f1b60  ▲",
        ),
        (
            "+0x98",
            "0x6f0e5840               0x6f0e5840               0x6f0e5840  ▲",
        ),
    ] {
        let line = line_with(&q, off);
        assert!(line.contains(expect), "三表槽值行 {off}: {line}");
    }
    // §3.3 wrapper 派发字节 re-pin
    assert!(
        q.contains("wrapper 0x6f0e34b0 派发＝0x6f0e34b9 call dword ptr [eax + 0x98]（b082 站）"),
        "0x98 派发 re-pin"
    );
    assert!(
        q.contains("wrapper 0x6f0e38d0 派发＝0x6f0e38d9 call dword ptr [eax + 0x64]（b08c 站）"),
        "0x64 派发 re-pin"
    );
    assert!(
        q.contains("wrapper 0x6f0e35b0 派发＝0x6f0e362e call dword ptr [ebx + 0x68]（b0b5 站）"),
        "0x68 派发 re-pin"
    );
    assert!(
        q.contains("wrapper 0x6f0e3670 派发＝0x6f0e367e jmp dword ptr [eax + 0x78]（b0ca 站）"),
        "0x78 尾跳 re-pin"
    );
    // §3.4 八件体转录关键钉
    let thunk = line_with(&q, "[pin] 0x6f0eeea0 = ");
    assert!(
        thunk.contains("e9ab6dffff"),
        "D3d 0x78 E9 尾跳字节: {thunk}"
    );
    assert!(
        q.contains("0x6f0eeea0  e9ab6dffff           jmp 0x6f0e5c50"),
        "尾跳转录行"
    );
    assert!(
        q.contains("0x6f0e5c50  c3                   ret"),
        "基体空 ret"
    );
    assert!(
        q.contains("0x6f0e5bc6  01415c               add dword ptr [ecx + 0x5c], eax"),
        "基计数体 [dev+0x5c]+=arg"
    );
    assert!(
        q.contains("0x6f0e7036  898128020000         mov dword ptr [ecx + 0x228], eax"),
        "0x64 三表同体 [dev+0x228]=arg"
    );
    assert!(
        q.contains("0x6f0e5881  c7872005000000000000 mov dword ptr [edi + 0x520], 0"),
        "UV 区 changed=0 站"
    );
    assert!(
        q.contains("0x6f0e5891  c7872005000001000000 mov dword ptr [edi + 0x520], 1"),
        "UV 区 changed=1 站"
    );
    assert!(
        q.contains("0x6f0eeab0  e80b71ffff           call 0x6f0e5bc0"),
        "D3d 绘制提交先调基计数"
    );
    assert!(
        q.contains("0x6f0eebb6  ff5130               call dword ptr [ecx + 0x30]"),
        "D3d 对象 vt+0x30"
    );
    assert!(
        q.contains("0x6f0eec00  ff9690010000         call dword ptr [esi + 0x190]"),
        "D3d 对象 vt+0x190"
    );
    assert!(
        q.contains("0x6f0f17d1  e8ea43ffff           call 0x6f0e5bc0"),
        "GL 绘制提交先调基计数"
    );
    assert!(
        q.contains("0x6f0f17d6  3bbe880b0000         cmp edi, dword ptr [esi + 0xb88]"),
        "GL 增容门 [dev+0xb88]<arg0"
    );
    assert!(
        q.contains("0x6f0f18aa  833df85dbc6f00       cmp dword ptr [0x6fbc5df8], 0"),
        "GL 扩展门 DAT_6fbc5df8"
    );
    assert!(
        q.contains("0x6f0f18be  ff15fc5dbc6f         call dword ptr [0x6fbc5dfc]"),
        "GL 扩展分派尾调"
    );
    // 产品常量（类层级＋安装体＋纯虚族＋派发站）
    assert_eq!(VT_CGXDEVICE_BASE, 0x6f95_d738, "基 vtable");
    assert_eq!(VT_CGXDEVICE_D3D, 0x6f95_d87c, "D3d vtable");
    assert_eq!(VT_CGXDEVICE_OPENGL, 0x6f95_d960, "GL vtable");
    assert_eq!(ADDR_POOL_LABEL_D3D, 0x6f95_d93c);
    assert_eq!(ADDR_POOL_LABEL_GL, 0x6f95_da14);
    assert_eq!(FN_DEVICE_SINGLETON_INSTALLER, 0x6f0e_2f50);
    assert_eq!(ST_DEVICE_SINGLETON_INSTALL, 0x6f0e_2fbd);
    assert_eq!(ST_DEVICE_CTOR_D3D_CALL, 0x6f0e_2fa7);
    assert_eq!(ST_DEVICE_CTOR_GL_CALL, 0x6f0e_2fb6);
    assert_eq!(PURECALL_THUNK, 0x6f77_1134);
    assert_eq!(PURECALL_SLOTS, [0x04, 0x24, 0x30, 0x34, 0x38]);
    assert_eq!(ST_DISPATCH_VT98, 0x6f0e_34b9);
    assert_eq!(ST_DISPATCH_VT64, 0x6f0e_38d9);
    assert_eq!(ST_DISPATCH_VT68, 0x6f0e_362e);
    assert_eq!(ST_DISPATCH_VT78_TAILJMP, 0x6f0e_367e);
    // 槽体表五行（apply＋四槽）三表目标体逐格对合
    assert_eq!(DEVICE_VT_SLOT_BODIES.len(), 5, "槽体表行数");
    for (off, base, d3d, gl) in [
        (0x04u32, PURECALL_THUNK, 0x6f0e_f170u32, 0x6f0e_a310u32),
        (0x64, 0x6f0e_7030, 0x6f0e_7030, 0x6f0e_7030),
        (0x68, 0x6f0e_5bc0, 0x6f0e_ea50, 0x6f0f_17a0),
        (0x78, 0x6f0e_5c50, 0x6f0e_eeea, 0x6f0f_1b60),
        (0x98, 0x6f0e_5840, 0x6f0e_5840, 0x6f0e_5840),
    ] {
        let row = DEVICE_VT_SLOT_BODIES
            .iter()
            .find(|r| r.slot == off)
            .unwrap_or_else(|| panic!("槽体表缺 +{off:#x}"));
        assert_eq!(
            (row.base, row.d3d, row.gl),
            (base, d3d, gl),
            "+{off:#x} 三表值"
        );
        assert!(!row.note.is_empty(), "+{off:#x} 语义句非空");
    }
    // 设备域偏移（slot 0x98 UV 区三偏移＋slot 0x64 写域）
    assert_eq!(DEVICE_FIELD_UV_MIRROR, 0x38c);
    assert_eq!(DEVICE_FIELD_UV_SNAPSHOT, 0x508);
    assert_eq!(DEVICE_FIELD_UV_CHANGED, 0x520);
    assert_eq!(DEVICE_FIELD_TEX_STAGE, 0x228);
}

// ── E13p 待提交队列冲刷链（EV4 §4 机械对拍；产品设备带不建模＝登记面） ──

#[test]
fn pending_flush_chain_e13p() {
    let q = load_summary_lf(SUM_Q);
    // §4.1 冲刷体站钉逐 pin
    for (key, bytes, tag) in [
        ("[pin] 0x6f0e54f7 = ", "8b4e28", "通道队列计数"),
        ("[pin] 0x6f0e5500 = ", "8b462c", "通道队列数组基"),
        ("[pin] 0x6f0e5503 = ", "49", "逆序 dec"),
        ("[pin] 0x6f0e550a = ", "8b862c050000", "缓存表基"),
        ("[pin] 0x6f0e5513 = ", "837c881000", "20B 条目脏位门"),
        ("[pin] 0x6f0e551d = ", "8b8638050000", "committed 表基"),
        ("[pin] 0x6f0e5544 = ", "ff5004", "★apply call [vt+4]"),
        ("[pin] 0x6f0e5550 = ", "f30f7e07", "committed←entry movq"),
        ("[pin] 0x6f0e5565 = ", "c7471000000000", "清脏"),
        ("[pin] 0x6f0e5572 = ", "c7462800000000", "排空复位"),
    ] {
        let line = line_with(&q, key);
        assert!(line.contains(bytes), "{tag} {key}: {line}");
    }
    assert!(
        q.contains("设备域字段表：+0x04/+0x08/+0x0c＝值队列{cap,count,array}（20B 条目）"),
        "字段表行"
    );
    // §4.2 入队侧 re-pin
    assert!(
        q.contains("FUN_6f0e6530 [0x6f0e6530,0x6f0e6564) 55B＝通道缓存值设定核：entry[0] 等值跳过门（首 dword）"),
        "6530 体界句"
    );
    assert!(
        q.contains("FUN_6f0e53e0 [0x6f0e53e0,0x6f0e54e2) 258B＝入队核"),
        "53e0 体界句（EV4 re-pin 258B）"
    );
    for (key, bytes, tag) in [
        ("[pin] 0x6f0e53f8 = ", "837c901000", "脏位门"),
        ("[pin] 0x6f0e544b = ", "c7431001000000", "脏位置 1"),
        ("[pin] 0x6f0e5458 = ", "3b4118", "代际门"),
        ("[pin] 0x6f0e54bb = ", "f30f7f01", "值队列 20B push"),
        ("[pin] 0x6f0e54bf = ", "894110", "条目代际写入"),
    ] {
        let line = line_with(&q, key);
        assert!(line.contains(bytes), "{tag} {key}: {line}");
    }
    // §4.3 触发站全谱（E8 恰 2＋E9 恰 2；产品表逐行形对合＋普查行原文）
    for row in FLUSH_TRIGGER_STATIONS {
        let line = line_with(&q, &format!("0x{:x} ∈", row.station));
        assert!(
            line.contains(row.form),
            "触发站 0x{:x} 形 {}: {}",
            row.station,
            row.form,
            line
        );
    }
    assert!(q.contains("E8 站 0x6f0eaa17 ∈ 0x6f0ea500"), "census 行①");
    assert!(
        q.contains("E9 站 0x6f0eaa50 ∈ 0x6f0ea500"),
        "census 行②（线性普查宿主）"
    );
    assert!(q.contains("E8 站 0x6f0ef8d1 ∈ 0x6f0ef590"), "census 行③");
    assert!(q.contains("E9 站 0x6f0ef930 ∈ 0x6f0ef590"), "census 行④");
    assert!(
        q.contains("③0x6f0eaa50＝FUN_6f0eaa30 [aa30,aa55) 37B 尾跳"),
        "真宿主③（尾跳壳 FUN_6f0eaa30＝产品表 row[1] host）"
    );
    assert_eq!(
        FLUSH_TRIGGER_STATIONS[1].host, 0x6f0e_aa30,
        "row[1] 宿主＝§③ 真宿主（非 census 线性归属）"
    );
    let tail = line_with(&q, "[pin] 0x6f0eaa50 = ");
    assert!(tail.contains("e99baaffff"), "每帧尾跳字节: {tail}");
    assert_eq!(FN_PERFRAME_ASSEMBLY_TAIL, 0x6f0e_aa30, "尾跳壳");
    assert!(
        q.contains("0x6f0eaa33  e848030000           call 0x6f0ead80"),
        "组装壳四 call 之一（ad80）"
    );
    assert!(
        q.contains("0x6f0eaa48  e8e3070000           call 0x6f0eb230"),
        "组装壳四 call 之四（eb230）"
    );
    assert!(
        q.contains("『FUN_6f0e54f0 为组合末站』精化＝末站实为 E9 尾跳"),
        "E-0254 组合末站精化句（摘要 §4.3）"
    );
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("＝组合链第五件「FUN_6f0e54f0」实为 E9 尾跳（非 call）＋冲刷触发面新录四站"),
        "E-0254 勘正候选句（详情档 §D）"
    );
    // §4.4 apply 站 GL 四通道域头 pin＋通道语义行
    assert!(
        q.contains("[pin 域] 0x6f0ea330 头=877b010000ff2485"),
        "ch0 call 域头"
    );
    assert!(
        q.contains("[pin 域] 0x6f0ea343 头=05840d956f9ff6c4"),
        "0x8037 imm 域头"
    );
    assert!(
        q.contains("[pin 域] 0x6f0ea390 头=008b04918bc8f30f"),
        "ch1 call 域头"
    );
    assert!(
        q.contains("[pin 域] 0x6f0ea3b9 头=1145ec660f6ec10f"),
        "0x1600/0x1602 imm 域头"
    );
    assert!(
        q.contains(
            "ch0＝glPolygonOffset(f×−16.0,−1.0f)+glEnable/glDisable(0x8037 GL_POLYGON_OFFSET_FILL)"
        ),
        "GL ch0 行"
    );
    assert!(
        q.contains("ch1＝glMaterialfv(0x408 GL_FRONT, 0x1602 GL_AMBIENT_AND_DIFFUSE, ARGB÷255)"),
        "GL ch1 行"
    );
    assert!(
        q.contains("ch2＝glMaterialfv(0x408 GL_FRONT, 0x1600 GL_EMISSION, ARGB÷255)"),
        "GL ch2 行"
    );
    assert!(
        q.contains("ch3＝glEnable/glDisable(0xba1 GL_TEXTURE_2D)"),
        "GL ch3 行"
    );
    assert!(
        q.contains("ARGB 解包＝a=byte3/r=byte2/g=byte1/b=byte0 ×(1/255=0.003921569)"),
        "ARGB 解包式"
    );
    assert!(
        q.contains(
            "ch0＝FUN_6f0ef3a0(0,0xc3,trunc(值))＝D3DRS_SLOPESCALEDEPTHBIAS（GL×−16 对应域）"
        ),
        "D3d ch0 行"
    );
    assert!(
        q.contains("0x44B 材质体（D3DMATERIAL9 尺寸 68B）"),
        "D3d 材质体行"
    );
    assert!(
        q.contains("FUN_6f0f01e0(0x3b808081)×2"),
        "1/255 装填常量位型"
    );
    assert!(
        q.contains("ch3＝FUN_6f0ef3a0(0,0x8f,布尔)＝状态 0x8f 布尔"),
        "D3d ch3 行"
    );
    assert!(q.contains("门 [dev+0x5a4]&0x1000000"), "D3d ch4 门");
    assert!(
        q.contains(
            "（通道语义对照：条带体尾段置 ch1=alpha<<24 打包／ch2=全色 → GL 材质双通道施加面）"
        ),
        "条带通道 1/2 施加面对合句"
    );
    assert!(
        q.contains("定谳＝EV3 §G 项4 闭合：冲刷体＝FUN_6f0e54f0（设备域方法，非闪电域）"),
        "定谳句"
    );
    // 产品常量（冲刷链登记面）
    assert_eq!(FN_PENDING_FLUSH_BODY, 0x6f0e_54f0);
    assert_eq!(ST_FLUSH_APPLY_CALL, 0x6f0e_5544);
    assert_eq!(ST_FLUSH_COMMIT_WRITEBACK, 0x6f0e_5550);
    assert_eq!(ST_FLUSH_CLEAR_DIRTY, 0x6f0e_5565);
    assert_eq!(ST_FLUSH_DRAIN_RESET, 0x6f0e_5572);
    assert_eq!(ST_CACHE_EQ_SKIP_GATE, 0x6f0e_6547);
    assert_eq!(ST_ENQUEUE_DIRTY_GATE, 0x6f0e_53f8);
    assert_eq!(ST_ENQUEUE_DIRTY_SET, 0x6f0e_544b);
    assert_eq!(
        ST_ENQUEUE_DEPTH_DEDUP_GATE, 0x6f0e_5458,
        "同深度去重门（EV5 §D 勘正采纳）"
    );
    assert_eq!(ST_ENQUEUE_VALUE_PUSH, 0x6f0e_54bb);
    assert_eq!(
        ST_ENQUEUE_CACHE_ENTRY_WRITE, 0x6f0e_54bf,
        "通道缓存表条目写（EV5 §D 勘正采纳）"
    );
    assert_eq!(DEVICE_FIELD_VAL_QUEUE, 0x04);
    assert_eq!(DEVICE_FIELD_DEPTH_COUNT, 0x18, "深度栈计数（EV5 §D 定谳）");
    assert_eq!(DEVICE_FIELD_CH_QUEUE, 0x24);
    assert_eq!(DEVICE_FIELD_CACHE_TABLE, 0x52c);
    assert_eq!(DEVICE_FIELD_COMMITTED_TABLE, 0x538);
    assert_eq!(ST_APPLY_CH0_GL, 0x6f0e_a330);
    assert_eq!(ST_APPLY_CH0_EN_GATE, 0x6f0e_a343);
    assert_eq!(ST_APPLY_CH1_GL, 0x6f0e_a390);
    assert_eq!(ST_APPLY_MAT_IMM_DOMAIN, 0x6f0e_a3b9);
    assert_eq!(FN_APPLY_D3D_STATE_HELPER, 0x6f0e_f3a0);
    assert_eq!(FN_APPLY_D3D_MAT_FILL, 0x6f0f_01e0);
    // 通道语义表五行逐格（GL/D3d 语义串与摘要行对合）
    assert_eq!(APPLY_CHANNEL_SEMANTICS.len(), 5, "通道语义表行数");
    let channels: Vec<u8> = APPLY_CHANNEL_SEMANTICS.iter().map(|c| c.channel).collect();
    assert_eq!(channels, vec![0, 1, 2, 3, 4], "通道号 0..4");
    assert!(
        APPLY_CHANNEL_SEMANTICS[0].gl.contains("0x8037")
            && APPLY_CHANNEL_SEMANTICS[0].d3d.contains("0xc3"),
        "ch0 双后端语义"
    );
    assert!(
        APPLY_CHANNEL_SEMANTICS[1].gl.contains("0x1602")
            && APPLY_CHANNEL_SEMANTICS[2].gl.contains("0x1600"),
        "ch1/ch2 GL 材质 imm"
    );
    assert!(
        APPLY_CHANNEL_SEMANTICS[1].note.contains("通道 1")
            && APPLY_CHANNEL_SEMANTICS[2].note.contains("通道 2"),
        "条带尾段通道 1/2 施加面对合注记"
    );
    assert!(
        APPLY_CHANNEL_SEMANTICS[4].d3d.contains("0x1000000")
            && APPLY_CHANNEL_SEMANTICS[4].gl.contains("GL 面无此通道"),
        "ch4 D3d 独有"
    );
}

// ── E13q 噪声填充体逐指令锚（EV4 §5 机械对拍；行为面＝既有 emu 套件承载） ──

#[test]
fn noise_fill_body_e13q() {
    let q = load_summary_lf(SUM_Q);
    // §5 体界＋调用普查行
    assert!(
        q.contains(
            "== §5 ⑤噪声填充体 FUN_6f87a410 [0x6f87a410, 0x6f87a6bd) 685B 全转录＝逐指令 =="
        ),
        "§5 节题（体界 685B）"
    );
    assert!(
        q.contains(
            "调用站普查：{'0x6f0d3620': 1, '0x6f199400': 3, '0x6f7712e0': 1, '0x6f771f7a': 1}"
        ),
        "调用普查行（sqrt/trunc/resize 恰 1、RNG 恰 3）"
    );
    // §5 关键 pin（修正表/RNG 实例）
    let shr = line_with(&q, "[pin] 0x6f87a4ad = ");
    assert!(shr.contains("c1e91f"), "shr ecx,0x1f: {shr}");
    let addsd = line_with(&q, "[pin] 0x6f87a4b5 = ");
    assert!(
        addsd.contains("f20f5804cdc017956f"),
        "修正表 addsd（trunc 转换）: {addsd}"
    );
    let addsd_ring = line_with(&q, "[pin] 0x6f87a60e = ");
    assert!(
        addsd_ring.contains("f20f5804c5c017956f"),
        "环内 i 转换同表: {addsd_ring}"
    );
    let rng_pin = line_with(&q, "[pin] 0x6f87a520 = ");
    assert!(
        rng_pin.contains("b9a016bf6f"),
        "RNG 实例 0x6fbf16a0: {rng_pin}"
    );
    // §5.1 语义定谳句逐句
    assert!(
        q.contains("shr ecx,0x1f(逻辑)+addsd [ecx*8+0x6f9517c0]（修正表 {0.0, 2^32}）"),
        "修正表语义句"
    );
    assert!(
        q.contains("抖动×3＝FUN_6f199400(ecx=0x6fbf16a0)（闪电域 BSS RNG 状态体）：u&0x7fffff|0x3f800000∈[1,2)"),
        "抖动式语义句"
    );
    assert!(
        q.contains("u<0→2.0−x / u≥0→x−2.0 ⇒ (−1,1) 对称三轴 → ×amp 加到点坐标（12B 步进 0xc）"),
        "抖动对称语义句"
    );
    assert!(q.contains("amp=NoiseScale[rec+0x3c]×len"), "amp 语义句");
    assert!(q.contains("点0←A（12B）/点n←B（12B）"), "端点装填句");
    assert!(
        q.contains("amp=NoiseScale[rec+0x3c]×len；FUN_6f0d3620(n+1)＝容器 resize（{count,cap,ptr@+8} 布局）"),
        "§5.1 装配序句"
    );
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains(
            "inv=1.0f/(float)(n_double)→amp=NoiseScale[rec+0x3c]×len→FUN_6f0d3620(n+1) 容器 resize"
        ),
        "详情档 §E 装配序句"
    );
    assert!(
        doc.contains("混合环消费（EV3 §B 0.75/0.25→[rec+0x54]）原样"),
        "混合环消费原样句（详情档 §E）"
    );
    assert!(
        doc.contains("病态输入面（ASL≤0/非有限 len/截断 n<2）＝FHRES-EV §A 已 emu 定谳"),
        "病态面引用句（详情档 §E）"
    );
    // 产品常量（E13q 锚）
    assert_eq!(ADDR_SEGMENT_RNG_SLOT, 0x6fbf_16a0, "闪电域 BSS RNG 状态体");
    assert_eq!(FN_NOISE_RNG_NEXT, 0x6f19_9400, "RNG 步进体");
    assert_eq!(
        ADDR_DOUBLE_CORRECTION_TABLE, 0x6f95_17c0,
        "(double)(unsigned) 修正表"
    );
    assert_eq!(ADDR_F32_2_0, 0x6f95_ad98, "2.0f 常量");
    assert_eq!(FN_NOISE_RESIZE, 0x6f0d_3620, "容器 resize 体");
    assert_eq!(FN_TRUNC_HELPER, 0x6f77_12e0, "截断助手");
    // 抖动式位型两支（Sterbenz：2.0−f 对 f∈[1,2) 精确；python 预推）
    let f = f32::from_bits((0x8123_4567u32 & 0x007f_ffff) | 0x3f80_0000);
    assert_eq!(
        (2.0f32 - f).to_bits(),
        0x3f39_7532,
        "u<0 支＝2.0f−f（合成 u32 0x81234567）"
    );
    let f2 = f32::from_bits((0x0123_4567u32 & 0x007f_ffff) | 0x3f80_0000);
    assert_eq!(
        (f2 - 2.0f32).to_bits(),
        0xbf39_7532,
        "u≥0 支＝f−2.0f（合成 u32 0x01234567）"
    );
    // 产品行为对拍（点0←A/点n←B＝端点装填句承载；A=(10,20,30)/B=(110,120,30)/ASL=20
    // →len=√20000→trunc(len/20+2)=9→点数=10，默认 RNG {0,0} 开局＝E12 定谳）
    let mut mgr = LightningManager::new();
    mgr.table.insert_row(LightningDataRow {
        name: "W4NOISE".to_string(),
        comment: String::new(),
        dir: String::new(),
        file: String::new(),
        texture_path: None,
        avg_seg_len: 20.0,
        width: 3.5,
        color: 0xFF80_4020,
        noise_scale: 0.5,
        tex_coord_scale: 2.0,
        duration: 3.0,
        valid: true,
    });
    let h = mgr.add_lightning_ex(
        Some("W4NOISE"),
        false,
        10.0,
        20.0,
        30.0,
        110.0,
        120.0,
        30.0,
        |_, _| true,
    );
    let pts = mgr.generate_geometry(h).expect("几何生成");
    assert_eq!(pts.len(), 10, "点数＝trunc(len/ASL+2)+1＝10（len=√20000）");
    assert_eq!(pts[0], [10.0, 20.0, 30.0], "点0←A（12B 端点装填）");
    assert_eq!(pts[9], [110.0, 120.0, 30.0], "点n←B（12B 端点装填）");
}

// ── E13r 基 vt 纯虚槽族业务命名＝五槽 resolve 双后端对偶（EV5 §1 机械对拍） ──

#[test]
fn device_vt_slot_resolve_e13r() {
    let r = load_summary_lf(SUM_R);
    // §1.1 纯虚槽族 resolve 钉（thunk 字节＋五槽三表值行）
    let thunk = line_with(&r, "[pin] 0x6f771134 = ");
    assert!(
        thunk.contains("ff2584e4946f"),
        "纯虚 thunk jmp [0x6f94e484]: {thunk}"
    );
    assert!(
        r.contains("IAT [0x6f94e484] = MSVCR120.dll!_purecall"),
        "IAT _purecall"
    );
    let r24 = line_with(&r, "vt+0x24：基=");
    assert!(
        r24.contains("D3d=0x6f0ec230") && r24.contains("GL=0x6f0e78a0"),
        "slot9 resolve: {r24}"
    );
    let r30 = line_with(&r, "vt+0x30：基=");
    assert!(
        r30.contains("D3d=0x6f0ecc50") && r30.contains("GL=0x6f0f0a70"),
        "slot12 resolve: {r30}"
    );
    let r34 = line_with(&r, "vt+0x34：基=");
    assert!(
        r34.contains("D3d=0x6f0ecce0") && r34.contains("GL=0x6f0e7440"),
        "slot13 resolve: {r34}"
    );
    let r38 = line_with(&r, "vt+0x38：基=");
    assert!(
        r38.contains("D3d=0x6f0ecb40") && r38.contains("GL=0x6f0f0a30"),
        "slot14 resolve: {r38}"
    );
    // slot9 双体 7B（GL +0x578／D3d +0x574）＝GetDC 实参域/MapWindowPoints 源窗口
    assert!(
        r.contains("8b8178050000") && r.contains("mov eax, dword ptr [ecx + 0x578]"),
        "slot9 GL 体字节（+0x578）"
    );
    assert!(
        r.contains("8b8174050000") && r.contains("mov eax, dword ptr [ecx + 0x574]"),
        "slot9 D3d 体字节（+0x574）"
    );
    let getdc = line_with(&r, "[pin] 0x6f0e78b3 = ");
    assert!(getdc.contains("ffb678050000"), "push [esi+0x578]: {getdc}");
    let getdc_call = line_with(&r, "[pin] 0x6f0e78b9 = ");
    assert!(
        getdc_call.contains("ff1520e8946f"),
        "call GetDC IAT: {getdc_call}"
    );
    assert!(
        r.contains("IAT [0x6f94e820] = USER32.dll!GetDC"),
        "GetDC IAT 名"
    );
    assert!(
        r.contains("命名＝slot9:GetWindowHandle（hWnd getter；GL 域 +0x578／D3d 域 +0x574）"),
        "slot9 命名行"
    );
    // slot12/13/14 命名行＋站钉
    assert!(r.contains("⇒ 命名＝GetRenderTargetRect"), "slot12 命名行");
    assert!(
        r.contains("movdqu xmm0, xmmword ptr [ecx + 0xbe4]"),
        "slot12 GL 视口域 movdqu"
    );
    let mwp = line_with(&r, "[pin] 0x6f0e7486 = ");
    assert!(
        mwp.contains("ff1530e8946f"),
        "MapWindowPoints IAT 站: {mwp}"
    );
    assert!(
        r.contains("IAT [0x6f94e830] = USER32.dll!MapWindowPoints"),
        "MapWindowPoints IAT 名"
    );
    assert!(r.contains("⇒ 命名＝GetClientScreenOrigin"), "slot13 命名行");
    let h30 = line_with(&r, "[pin] 0x6f0f0a30 = ");
    assert!(h30.contains("f30f1089f00b0000"), "slot14 体头 movss: {h30}");
    let comiss = line_with(&r, "[pin] 0x6f0f0a56 = ");
    assert!(comiss.contains("0f2f0d8c0d956f"), "comiss 1.0f: {comiss}");
    let seta = line_with(&r, "[pin] 0x6f0f0a5d = ");
    assert!(seta.contains("0f97c0"), "seta al: {seta}");
    assert!(r.contains("⇒ 命名＝CheckDeviceSurface"), "slot14 命名行");
    // §1.4 RTTI 型名串三件
    assert!(
        r.contains("基类 TD 0x6fb7e454 name = '.?AVCGxDevice@@'"),
        "RTTI 基类名"
    );
    assert!(
        r.contains("型名串 '.?AVCGxDeviceD3d@@' 命中 = ['0x6fb7e48c']"),
        "RTTI D3d 名"
    );
    assert!(
        r.contains("型名串 '.?AVCGxDeviceOpenGl@@' 命中 = ['0x6fb7e4a8']"),
        "RTTI GL 名（小写 l）"
    );
    // 产品五槽 resolve 表逐行对合（slot/base/d3d/gl/语义名）
    assert_eq!(DEVICE_VT_SLOT_RESOLVE.len(), 5, "五槽命名表行数");
    let exp_resolve = [
        (0x04u32, 0x6f0e_f170u32, 0x6f0e_a310u32, "apply"),
        (0x24, 0x6f0e_c230, 0x6f0e_78a0, "GetWindowHandle"),
        (0x30, 0x6f0e_cc50, 0x6f0f_0a70, "GetRenderTargetRect"),
        (0x34, 0x6f0e_cce0, 0x6f0e_7440, "GetClientScreenOrigin"),
        (0x38, 0x6f0e_cb40, 0x6f0f_0a30, "CheckDeviceSurface"),
    ];
    for (i, exp) in exp_resolve.iter().enumerate() {
        let row = &DEVICE_VT_SLOT_RESOLVE[i];
        assert_eq!(row.slot, exp.0, "resolve[{i}] slot");
        assert_eq!(
            row.base, PURECALL_THUNK,
            "resolve[{i}] base＝_purecall thunk"
        );
        assert_eq!(row.d3d, exp.1, "resolve[{i}] d3d 目标体");
        assert_eq!(row.gl, exp.2, "resolve[{i}] gl 目标体");
        assert!(
            row.name.contains(exp.3),
            "resolve[{i}] 语义名含「{}」: {}",
            exp.3,
            row.name
        );
    }
    // 产品站钉锚
    assert_eq!(DEVICE_FIELD_HWND_GL, 0x578, "GL hWnd 域");
    assert_eq!(DEVICE_FIELD_HWND_D3D, 0x574, "D3d hWnd 域");
    assert_eq!(FN_GETDC_CHAIN_BODY, 0x6f0e_78b0);
    assert_eq!(ST_GETDC_ARG_PUSH, 0x6f0e_78b3);
    assert_eq!(ST_GETDC_CALL, 0x6f0e_78b9);
    assert_eq!(ST_MAPWINDOWPOINTS_CALL, 0x6f0e_7486);
    assert_eq!(ST_SURFACE_GATE_COMISS, 0x6f0f_0a56);
    assert_eq!(ST_SURFACE_GATE_SETA, 0x6f0f_0a5d);
    assert_eq!(ADDR_RTTI_TD_BASE, 0x6fb7_e454);
    assert_eq!(ADDR_RTTI_NAME_D3D, 0x6fb7_e48c);
    assert_eq!(ADDR_RTTI_NAME_GL, 0x6fb7_e4a8);
    // slot14 GL 面积门机械对拍（(h−y)·(w−x)>1.0f＝comiss+seta 语义；python f32 独立预推）
    let gate = |x: f32, y: f32, w: f32, h: f32| (h - y) * (w - x) > 1.0f32;
    assert!(!gate(0.0, 0.0, 0.0, 0.0), "面积门 V1 全零＝假");
    assert!(
        !gate(0.0, 0.0, 1.0, 1.0),
        "面积门 V2 恰 1.0＝假（seta＝严格 above，ZF=1 不置位）"
    );
    assert!(gate(0.0, 0.0, 640.0, 480.0), "面积门 V3 640×480＝真");
    assert!(
        !gate(0.0, f32::NAN, 640.0, 480.0),
        "面积门 V4 NaN＝假（comiss 无序 CF=1→seta 不置位）"
    );
}

// ── E13s 35b0(ret 0x2c)→5bc0(ret 0x34) 栈参通路（EV5 §2 机械对拍；
//    callee 槽映射＝python push 序×cdecl 独立预推） ──

#[test]
fn draw_submit_stack_path_e13s() {
    let r = load_summary_lf(SUM_R);
    // §2.1 调用点（11 push 序＋寄存器两参）
    let site = line_with(&r, "[pin] 0x6f87b0b5 = ");
    assert!(
        site.contains("e8f68486ff"),
        "call 0x6f0e35b0（b0b5）: {site}"
    );
    assert!(
        r.contains("8b5660") && r.contains("mov edx, dword ptr [esi + 0x60]"),
        "调用点 edx=[esi+0x60]"
    );
    assert!(
        r.contains("8b4e5c") && r.contains("mov ecx, dword ptr [esi + 0x5c]"),
        "调用点 ecx=[esi+0x5c]"
    );
    let push6c = line_with(&r, "push dword ptr [esi + 0x6c]");
    assert!(
        push6c.contains("ff766c"),
        "调用点 push [esi+0x6c]: {push6c}"
    );
    let push_c = line_with(&r, "push 0xc");
    assert!(push_c.contains("6a0c"), "调用点首参 push 0xc: {push_c}");
    // §2.2 wrapper 三钉＋零归一五对（摘要节题「零归一四对」＝笔误，详情档句＝五对）
    let inc = line_with(&r, "[pin] 0x6f0e35b6 = ");
    assert!(inc.contains("ff053c54bc6f"), "inc [0x6fbc543c]: {inc}");
    let disp = line_with(&r, "[pin] 0x6f0e362e = ");
    assert!(disp.contains("ff5368"), "call [ebx+0x68]: {disp}");
    let ret2c = line_with(&r, "[pin] 0x6f0e3637 = ");
    assert!(ret2c.contains("c22c00"), "ret 0x2c: {ret2c}");
    assert!(
        r.contains("a2[ebp+0xc]==0 ⇒ a3[ebp+0x10]←0；a4[ebp+0x14]==0 ⇒ a5[ebp+0x18]←0"),
        "零归一对 1-2"
    );
    assert!(
        r.contains("a6[ebp+0x1c]==0 ⇒ a7[ebp+0x20]←0；a8[ebp+0x24]==0 ⇒ a9[ebp+0x28](esi)←0"),
        "零归一对 3-4"
    );
    assert!(
        r.contains("a10[ebp+0x2c]==0 ⇒ a11[ebp+0x30](ecx)←0"),
        "零归一对 5"
    );
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("**零归一五对**＝a2==0⇒a3←0"),
        "详情档 §B 零归一五对句（摘要节题「四对」笔误＝任务记录登记）"
    );
    // §2.4 基类体两钉＋双后端先调基站两钉＋通路定谳句
    let add = line_with(&r, "[pin] 0x6f0e5bc6 = ");
    assert!(add.contains("01415c"), "add [ecx+0x5c],eax: {add}");
    let ret34 = line_with(&r, "[pin] 0x6f0e5bca = ");
    assert!(ret34.contains("c23400"), "ret 0x34: {ret34}");
    let d3d_call = line_with(&r, "[pin] 0x6f0eeab0 = ");
    assert!(d3d_call.contains("e80b71ffff"), "D3d call 5bc0: {d3d_call}");
    let gl_call = line_with(&r, "[pin] 0x6f0f17d1 = ");
    assert!(gl_call.contains("e8ea43ffff"), "GL call 5bc0: {gl_call}");
    assert!(
        r.contains("通路定谳＝基体只消费 callee [ebp+8]"),
        "通路定谳句（摘要）"
    );
    assert!(
        doc.contains("wrapper 把 fastcall (ecx,edx) 上抛为 callee 首两栈参＋11 栈参平移，基体计数、派生体消费全参"),
        "详情档通路定谳句"
    );
    // §2.3 序位校正段（入口 ecx/edx＝callee 首两栈参）
    assert!(
        r.contains("即 callee 首两栈参＝")
            && r.contains("入口 ecx（[esi+0x5c]）与入口 edx（[esi+0x60]）"),
        "§2.3 序位校正句"
    );
    // 产品常量锚
    assert_eq!(ST_DRAW_CALL_SITE, 0x6f87_b0b5);
    assert_eq!(FN_DRAW_SUBMIT_WRAPPER, 0x6f0e_35b0);
    assert_eq!(ST_WRAPPER_COUNTER_INC, 0x6f0e_35b6);
    assert_eq!(ST_DISPATCH_VT68, 0x6f0e_362e);
    assert_eq!(ST_WRAPPER_RET_2C, 0x6f0e_3637);
    assert_eq!(FN_DRAW_SUBMIT_BASE_BODY, 0x6f0e_5bc0);
    assert_eq!(ST_BASE_BODY_COUNTER_ADD, 0x6f0e_5bc6);
    assert_eq!(ST_BASE_BODY_RET_34, 0x6f0e_5bca);
    assert_eq!(ST_D3D_CALL_BASE_BODY, 0x6f0e_eab0);
    assert_eq!(ST_GL_CALL_BASE_BODY, 0x6f0f_17d1);
    // 11 栈参表逐格（值面＝摘要栈参表两行）
    let exp_args = [
        (0x08u32, "0xc"),
        (0x0c, "0"),
        (0x10, "0"),
        (0x14, "0"),
        (0x18, "0"),
        (0x1c, "0"),
        (0x20, "0"),
        (0x24, "[esi+0x6c]"),
        (0x28, "8"),
        (0x2c, "0"),
        (0x30, "0"),
    ];
    assert_eq!(DRAW_SUBMIT_CALL_ARGS.len(), exp_args.len(), "11 栈参");
    for (i, (slot, val)) in exp_args.iter().enumerate() {
        assert_eq!(DRAW_SUBMIT_CALL_ARGS[i].0, *slot, "call_args[{i}] 槽");
        assert_eq!(DRAW_SUBMIT_CALL_ARGS[i].1, *val, "call_args[{i}] 值");
    }
    // 零归一五对站对＋真值表机械对拍（python 预推 V1–V5；期望值不取自实现输出）
    assert_eq!(
        DRAW_SUBMIT_ZERO_NORM_PAIRS,
        [
            (0x0c, 0x10),
            (0x14, 0x18),
            (0x1c, 0x20),
            (0x24, 0x28),
            (0x2c, 0x30)
        ],
        "零归一五对站对"
    );
    let mut v1 = [0xc, 0, 0, 0, 0, 0, 0, 0x77, 8, 0, 0];
    draw_submit_arg_zero_norm(&mut v1);
    assert_eq!(
        v1,
        [0xc, 0, 0, 0, 0, 0, 0, 0x77, 8, 0, 0],
        "V1 a8≠0＝a9 保 8"
    );
    let mut v2 = [0xc, 0, 0, 0, 0, 0, 0, 0, 8, 0, 0];
    draw_submit_arg_zero_norm(&mut v2);
    assert_eq!(v2, [0xc, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0], "V2 a8==0＝a9 归零");
    let mut v3 = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11];
    draw_submit_arg_zero_norm(&mut v3);
    assert_eq!(
        v3,
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11],
        "V3 全非零＝恒等透传"
    );
    let mut v4 = [0u32; 11];
    draw_submit_arg_zero_norm(&mut v4);
    assert_eq!(v4, [0u32; 11], "V4 全零＝全零");
    let mut v5 = [0, 0, 0x55, 0, 0x66, 0, 0x77, 0, 0x88, 0, 0x99];
    draw_submit_arg_zero_norm(&mut v5);
    assert_eq!(v5, [0u32; 11], "V5 guard 全零＝值位全归零");
    // callee 13 槽映射（机械自洽：末槽 0x38＝0x8+12×4；ret 0x34=52B=13 dword；
    // 摘要/doc 端点「a11′→[ebp+0x34]」＝勘正候选归 EV5 归属窗）
    assert_eq!(DRAW_SUBMIT_CALLEE_MAP.len(), 13, "13 参");
    assert_eq!(0x34, 52, "ret 0x34＝52B");
    assert_eq!(52 / 4, 13, "＝13 dword 清栈自洽");
    assert_eq!(
        DRAW_SUBMIT_CALLEE_MAP[12].0,
        0x8 + 12 * 4,
        "末槽＝0x38＝a11′（机械推导）"
    );
    assert_eq!(DRAW_SUBMIT_CALLEE_MAP[0].0, 0x08, "首槽＝入口 ecx");
    assert_eq!(DRAW_SUBMIT_CALLEE_MAP[1].0, 0x0c, "次槽＝入口 edx");
    assert!(DRAW_SUBMIT_CALLEE_MAP[2].1.contains("a1"), "槽 0x10＝a1");
    assert!(DRAW_SUBMIT_CALLEE_MAP[10].1.contains("a9"), "槽 0x30＝a9′");
    assert!(
        DRAW_SUBMIT_CALLEE_MAP[12].1.contains("a11"),
        "槽 0x38＝a11′"
    );
}

// ── E13t 死站成因＋家族 wiring 图（EV5 §3 机械对拍；载体＝fx_env::lightning） ──

#[test]
fn width_setter_dead_cause_e13t() {
    let r = load_summary_lf(SUM_R);
    // §3.1 四通道零引用复证
    assert!(r.contains("E8/E9 rel32 → 0x6f87b390：0 站 []"), "E8/E9 零");
    assert!(
        r.contains("0F8x rel32 → 0x6f87b390：0 站 []"),
        "0F8x 补通道零"
    );
    assert!(r.contains("全段 dword 绝对引用：0 站 []"), "dword 绝对零");
    // §3.2 家族 wiring 图 13 行（产品表＝机械转录逐行对合）
    let exp_family: [(u32, bool, u32); 13] = [
        (0x6f87_b130, false, 0),
        (0x6f87_b180, false, 0),
        (0x6f87_b1b0, false, 0),
        (0x6f87_b1d0, false, 0),
        (0x6f87_b1e0, true, 0x6f76_f593),
        (0x6f87_b200, true, 0x6f76_f5af),
        (0x6f87_b230, false, 0),
        (0x6f87_b250, false, 0),
        (0x6f87_b290, false, 0),
        (0x6f87_b2b0, false, 0),
        (0x6f87_b2d0, false, 0),
        (0x6f87_b310, true, 0x6f87_a3f4),
        (0x6f87_b390, false, 0),
    ];
    assert_eq!(
        WIDTH_SETTER_FAMILY_WIRING.len(),
        exp_family.len(),
        "家族 13 行"
    );
    for (i, (addr, alive, caller)) in exp_family.iter().enumerate() {
        let row = &WIDTH_SETTER_FAMILY_WIRING[i];
        assert_eq!(row.addr, *addr, "family[{i}] addr");
        assert_eq!(row.alive, *alive, "family[{i}] alive");
        assert_eq!(row.caller, *caller, "family[{i}] caller");
    }
    assert_eq!(
        WIDTH_SETTER_FAMILY_WIRING
            .iter()
            .filter(|x| x.alive)
            .count(),
        3,
        "活体恰三件"
    );
    assert!(
        r.contains("0x6f87b1e0  E8=1 dword=0  ALIVE  callers=0x6f76f593"),
        "wiring 行 b1e0"
    );
    assert!(
        r.contains("0x6f87b310  E8=1 dword=0  ALIVE  callers=0x6f87a3f4"),
        "wiring 行 b310"
    );
    assert!(
        r.contains("0x6f87b390  E8=0 dword=0  DEAD"),
        "wiring 行 b390"
    );
    assert!(
        r.contains("死体十件（b130/b180/b1b0/b1d0/b230/b250/b290/b2b0/b2d0/b390）＝E8 零＋dword 零＝整块未接线"),
        "死体十件句"
    );
    // §3.3 宽度域读写面（写恰 2/读恰 5）
    let wpin = line_with(&r, "[pin] 0x6f87b398 = ");
    assert!(wpin.contains("f30f11411c"), "死站体写指令: {wpin}");
    assert!(
        r.contains("写站恰 2＝0x6f87a3ad（创建体，EV4 §A ★站）＋0x6f87b398（本死站体）"),
        "写站恰 2 句"
    );
    assert!(
        r.contains(
            "读站恰 5（记录域）＝0x6f87a312, 0x6f87ad58, 0x6f87ade0, 0x6f87ae61, 0x6f87aebe"
        ),
        "读站恰 5 句"
    );
    assert_eq!(
        WIDTH_READ_STATIONS,
        [
            0x6f87_a312,
            0x6f87_ad58,
            0x6f87_ade0,
            0x6f87_ae61,
            0x6f87_aebe
        ],
        "读站表五站"
    );
    assert_eq!(ST_WIDTH_WRITE_DEAD_BODY, 0x6f87_b398);
    assert_eq!(ST_WIDTH_WRITE_CREATE, 0x6f87_a3ad);
    // §3.4 成因定谳四支句（摘要）＋详情档句
    assert!(r.contains("成因＝**未接线 API 残留**"), "成因定谳句");
    assert!(r.contains("a) 非内联：内联需要 caller"), "非内联句");
    assert!(r.contains("b) 非替换：无同语义替身被引用"), "非替换句");
    assert!(
        r.contains("c) 成因＝**未接线 API 残留**：编译器完整产出记录级 setter"),
        "选择性接线句"
    );
    assert!(
        r.contains("d) 版本对比（上游布线/他版本 native 行）＝单基线不可测＝登记不越证"),
        "版本对比不越证句"
    );
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("**成因定谳＝未接线 API 残留**"),
        "详情档 §C 成因定谳句"
    );
    assert!(doc.contains("选择性接线的残留 API 面"), "详情档布线层句");
    // 产品载体锚（lightning.rs）
    assert_eq!(FN_WIDTH_SETTER_DEAD, 0x6f87_b390);
}

// ── E13u 深度栈计数＋值队列消费方＝弹回体（EV5 §4 机械对拍） ──

#[test]
fn depth_stack_pop_body_e13u() {
    let r = load_summary_lf(SUM_R);
    // §4.1 弹回体五钉
    for (pin, bytes) in [
        ("[pin] 0x6f0e625e = ", "8b5718"),
        ("[pin] 0x6f0e6264 = ", "8b5c90fc"),
        ("[pin] 0x6f0e6281 = ", "8b5f0c"),
        ("[pin] 0x6f0e62ad = ", "8b4f30"),
        ("[pin] 0x6f0e63bb = ", "897718"),
    ] {
        let l = line_with(&r, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    // §4.2 压栈体三钉＋递增/递减 ★句
    for (pin, bytes) in [
        ("[pin] 0x6f0e63d1 = ", "8b5908"),
        ("[pin] 0x6f0e6415 = ", "894604"),
        ("[pin] 0x6f0e6396 = ", "8d4f14"),
    ] {
        let l = line_with(&r, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert!(
        r.contains("# ★[esi+4]←eax＝[dev+0x18]++（0x6f0e6415）"),
        "递增站 ★句"
    );
    assert!(
        r.contains("# ★[dev+0x18]←esi＝深度递减站（0x6f0e63bb）"),
        "递减站 ★句"
    );
    // §4.3 wrapper caller 全谱（产品数组＝逐站对合 9/8）
    assert_eq!(
        DEPTH_PUSH_WRAPPER_CALLERS,
        [
            0x6f13_a212,
            0x6f13_a288,
            0x6f13_a63d,
            0x6f13_a843,
            0x6f13_a89a,
            0x6f19_bcbf,
            0x6f19_bce9,
            0x6f2d_7d93,
            0x6f87_b052,
        ],
        "压栈 caller 9 站"
    );
    assert_eq!(
        DEPTH_POP_WRAPPER_CALLERS,
        [
            0x6f13_a34c,
            0x6f13_a373,
            0x6f13_a6c3,
            0x6f13_a8e8,
            0x6f13_a8ff,
            0x6f19_bd2e,
            0x6f2d_7e22,
            0x6f87_b0cf,
        ],
        "弹回 caller 8 站"
    );
    // §4.4 去重门/深度读出/深度写入三钉（54bb/54bf→54c8 站归属勘正）
    for (pin, bytes) in [
        ("[pin] 0x6f0e5458 = ", "3b4118"),
        ("[pin] 0x6f0e54c5 = ", "8b4018"),
        ("[pin] 0x6f0e54c8 = ", "89430c"),
    ] {
        let l = line_with(&r, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert!(
        r.contains(
            "定谳＝dev+0x18 为**深度栈计数**（保存栈深度，push++/pop-- 单调往返；无代际循环递增）"
        ),
        "深度栈计数定谳句"
    );
    assert!(
        r.contains("53e0 门＝「同深度不重复入队」"),
        "同深度去重门句"
    );
    // 容器布局补域表（granularity/深度栈三域）
    assert!(
        r.contains("+0x04 值队列{+04 cap,+08 count,+0c array,+10 granularity}"),
        "值队列补 granularity"
    );
    assert!(
        r.contains("+0x14 深度栈{+14 cap,+18 count,+1c array}（4B 条目＝标记）；"),
        "深度栈三域"
    );
    assert!(
        r.contains("+0x24 通道队列{+24 cap,+28 count,+2c array,+30 granularity}"),
        "通道队列补 granularity"
    );
    // 闭环语义句（值队列消费方＝弹回体）
    assert!(
        r.contains("弹回语义＝逆序回放值队列至深度标记"),
        "弹回语义句"
    );
    assert!(
        r.contains("后续冲刷 FUN_6f0e54f0 再施加＝状态弹回复原闭环"),
        "闭环句"
    );
    assert!(
        r.contains("压栈语义＝wrapper 36d0 尾跳→63d0(this=dev)"),
        "压栈语义句"
    );
    // 产品常量（DEPTH 系改名＋补域＋站钉全录）
    assert_eq!(DEVICE_FIELD_DEPTH_COUNT, 0x18, "深度栈计数");
    assert_eq!(DEVICE_FIELD_DEPTH_CAP, 0x14);
    assert_eq!(DEVICE_FIELD_DEPTH_ARRAY, 0x1c);
    assert_eq!(DEVICE_FIELD_VAL_QUEUE_GRAIN, 0x10);
    assert_eq!(DEVICE_FIELD_CH_QUEUE_GRAIN, 0x30);
    assert_eq!(ST_ENQUEUE_DEPTH_DEDUP_GATE, 0x6f0e_5458);
    assert_eq!(ST_ENQUEUE_DEPTH_READ, 0x6f0e_54c5);
    assert_eq!(ST_ENQUEUE_VALQUEUE_DEPTH_WRITE, 0x6f0e_54c8);
    assert_eq!(ST_ENQUEUE_CACHE_ENTRY_WRITE, 0x6f0e_54bf);
    assert_eq!(ST_ENQUEUE_VALUE_PUSH, 0x6f0e_54bb);
    assert_eq!(FN_DEPTH_PUSH_WRAPPER, 0x6f0e_36d0);
    assert_eq!(FN_DEPTH_POP_WRAPPER, 0x6f0e_36c0);
    assert_eq!(FN_CONTAINER_PUSHBACK_BODY, 0x6f0e_63d0);
    assert_eq!(FN_STATE_POP_BODY, 0x6f0e_6250);
    assert_eq!(ST_DEPTH_PUSH_MARK_LOAD, 0x6f0e_63d1);
    assert_eq!(ST_DEPTH_PUSH_INC, 0x6f0e_6415);
    assert_eq!(ST_DEPTH_POP_DEPTH_READ, 0x6f0e_625e);
    assert_eq!(ST_DEPTH_POP_TOP_READ, 0x6f0e_6264);
    assert_eq!(ST_DEPTH_POP_VALQUEUE_BASE, 0x6f0e_6281);
    assert_eq!(ST_DEPTH_POP_GRAIN_ALIGN, 0x6f0e_62ad);
    assert_eq!(ST_DEPTH_POP_DIRTY_RESET, 0x6f0e_6317);
    assert_eq!(ST_DEPTH_POP_CACHE_WRITEBACK, 0x6f0e_6324);
    assert_eq!(ST_DEPTH_POP_DEC, 0x6f0e_63bb);
    assert_eq!(ST_DEPTH_STACK_CONTAINER_LEA, 0x6f0e_6396);
}

// ── E13v 回调目标集＋resolver 宿主域（EV5 §5/§6 机械对拍；载体＝fx_env::lightning） ──

#[test]
fn callback_target_set_resolver_hosts_e13v() {
    let r = load_summary_lf(SUM_R);
    // §5.1 分派协议 re-pin 五钉（产品补钉两站 a9ee/aa16）
    for (pin, bytes) in [
        ("[pin] 0x6f87a9e1 = ", "8bb784000000"),
        ("[pin] 0x6f87a9f6 = ", "8b8f88000000"),
        ("[pin] 0x6f87a9ee = ", "8d54243c"),
        ("[pin] 0x6f87aa16 = ", "50"),
        ("[pin] 0x6f87aa1d = ", "ffd6"),
    ] {
        let l = line_with(&r, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert_eq!(ST_CALLBACK_START_BUF_LEA, 0x6f87_a9ee);
    assert_eq!(ST_CALLBACK_END_BUF_PUSH, 0x6f87_aa16);
    assert_eq!(ST_CALLBACK_CALL, 0x6f87_aa1d);
    assert_eq!(ST_CALLBACK_LOAD, 0x6f87_a9e1);
    assert_eq!(ST_CTX_LOAD, 0x6f87_a9f6);
    assert!(
        r.contains("回调签名＝(ecx=ctx 对象, edx=&start 端点出参 12B, 栈=&end 端点出参 12B)"),
        "回调签名句"
    );
    // §5.2 16 站目标集（产品表逐站对合＋计数 6/8/1/1）
    let exp_targets: [(u32, u32); 16] = [
        (0x6f4cb_350, 0x6f6b_7310),
        (0x6f4d_288c, 0),
        (0x6f503_c40, 0x6f6b_7310),
        (0x6f508_e2c, 0),
        (0x6f5d_6ad3, 0x6f6b_7310),
        (0x6f5d_6af0, 0x6f6b_7310),
        (0x6f5d_c22f, 0),
        (0x6f5d_c24c, 0),
        (0x6f629_aa0, 0x6f624_6f0),
        (0x6f629_ac0, 0x6f6b_7310),
        (0x6f629_ae3, 0x6f624_870),
        (0x6f62f_51c, 0),
        (0x6f62f_53c, 0),
        (0x6f62f_55f, 0),
        (0x6f6b_8470, 0x6f6b_7310),
        (0x6f6b_9a5c, 0),
    ];
    assert_eq!(
        STRIP_CALLBACK_TARGET_STATIONS.len(),
        exp_targets.len(),
        "目标集 16 站"
    );
    for (i, (station, target)) in exp_targets.iter().enumerate() {
        let row = &STRIP_CALLBACK_TARGET_STATIONS[i];
        assert_eq!(row.station, *station, "target[{i}] station");
        assert_eq!(row.target, *target, "target[{i}] target");
    }
    let counts = |t: u32| {
        STRIP_CALLBACK_TARGET_STATIONS
            .iter()
            .filter(|x| x.target == t)
            .count()
    };
    assert_eq!(counts(0x6f6b_7310), 6, "主目标×6");
    assert_eq!(counts(STRIP_CALLBACK_TARGET_NULL), 8, "NULL×8");
    assert_eq!(counts(0x6f624_6f0), 1, "体 2×1");
    assert_eq!(counts(0x6f624_870), 1, "体 3×1");
    assert!(
        r.contains("目标集计数＝0x6f6b7310×6／NULL×8／0x6f6246f0×1／0x6f624870×1（合计 16）"),
        "目标集计数句"
    );
    // §5.2 站钉抽样（mov/xor 字节钉）
    let pin_main = line_with(&r, "[pin] 0x6f4cb349 = ");
    assert!(
        pin_main.contains("ba10736b6f"),
        "mov edx,0x6f6b7310: {pin_main}"
    );
    let pin_null = line_with(&r, "[pin] 0x6f4d288a = ");
    assert!(pin_null.contains("33d2"), "xor edx,edx: {pin_null}");
    let pin_b = line_with(&r, "[pin] 0x6f629a99 = ");
    assert!(pin_b.contains("baf046626f"), "mov edx,0x6f6246f0: {pin_b}");
    let pin_c = line_with(&r, "[pin] 0x6f629adc = ");
    assert!(pin_c.contains("ba7048626f"), "mov edx,0x6f624870: {pin_c}");
    // §5.3 回调三体关键站钉十枚＋三体同构/定谳句
    for (pin, bytes) in [
        ("[pin] 0x6f6b732e = ", "e81dce98ff"),
        ("[pin] 0x6f6b7356 = ", "e82507fbff"),
        ("[pin] 0x6f6b7376 = ", "ff527c"),
        ("[pin] 0x6f6b738e = ", "e81d7afbff"),
        ("[pin] 0x6f62470e = ", "e83dfaa1ff"),
        ("[pin] 0x6f62473f = ", "e86ca60400"),
        ("[pin] 0x6f62475d = ", "ff90b8000000"),
        ("[pin] 0x6f62488e = ", "e8bdf8a1ff"),
        ("[pin] 0x6f6248ba = ", "ff92b8000000"),
        ("[pin] 0x6f6248e8 = ", "8b80e4000000"),
    ] {
        let l = line_with(&r, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert!(
        r.contains("三体同构＝ctx 句柄对 [edi+0x24]∧[edi+0x28]／[edi+0x30]∧[edi+0x34]（−1=缺省）→FUN_6f044150"),
        "三体同构句"
    );
    assert!(
        r.contains(
            "定谳＝回调 esi 目标实现体＝三体＋NULL 直通；语义命名＝**对象挂接端点供给回调族**"
        ),
        "定谳句"
    );
    // 产品锚（lightning.rs）
    assert_eq!(FN_STRIP_CALLBACK_MAIN, 0x6f6b_7310);
    assert_eq!(FN_STRIP_CALLBACK_B, 0x6f624_6f0);
    assert_eq!(FN_STRIP_CALLBACK_C, 0x6f624_870);
    assert_eq!(FN_CB_HANDLE_RESOLVE, 0x6f04_4150);
    assert_eq!(FN_CB_ENDPOINT_HELPER_A, 0x6f66_edb0);
    assert_eq!(FN_CB_ENDPOINT_HELPER_B, 0x6f03_b720);
    assert_eq!(STRIP_CALLBACK_TARGET_NULL, 0);
    // §6 16 宿主域表（产品表逐行对合＋站对合目标表同行）
    let exp_hosts: [u32; 16] = [
        0x6f4cb_340,
        0x6f4d_2880,
        0x6f503_c30,
        0x6f508_e20,
        0x6f5d_6ac0,
        0x6f5d_6ae0,
        0x6f5d_c220,
        0x6f5d_c240,
        0x6f629_a90,
        0x6f629_ab0,
        0x6f629_ad0,
        0x6f62f_510,
        0x6f62f_530,
        0x6f62f_550,
        0x6f6b_8460,
        0x6f6b_9a50,
    ];
    assert_eq!(RESOLVER_HOST_TABLE.len(), exp_hosts.len(), "宿主 16 行");
    for (i, host) in exp_hosts.iter().enumerate() {
        assert_eq!(RESOLVER_HOST_TABLE[i].host, *host, "host[{i}]");
        assert_eq!(
            RESOLVER_HOST_TABLE[i].station, STRIP_CALLBACK_TARGET_STATIONS[i].station,
            "host[{i}] station 对合目标表"
        );
    }
    // 摘要宿主行抽样（界/E8 caller=0/串锚机械面）
    let h1 = line_with(&r, "宿主 0x6f4cb340 ");
    assert!(
        h1.contains("22B") && h1.contains("0x6f4cb350"),
        "宿主行 4cb340: {h1}"
    );
    let h12 = line_with(&r, "宿主 0x6f62f510 ");
    assert!(
        h12.contains("18B") && h12.contains("E8 caller=0"),
        "宿主行 62f510: {h12}"
    );
    // WidgetDamageData 域锚
    assert!(
        r.contains(
            "宿主域素材：0x6f6b81c0 宿主内 3×push 0x6fbb1e7c＝'.?AUWidgetDamageData@@' 型名串"
        ),
        "域锚句"
    );
    assert!(
        r.contains("活档直读 0x6fbb1e7c = '.?AUWidgetDamageData@@'"),
        "型名串直读行"
    );
    assert_eq!(ADDR_WIDGET_DAMAGE_DATA_NAME, 0x6fbb_1e7c);
    assert_eq!(RESOLVER_HOST_DAMAGE_DOMAIN, 0x6f6b_81c0);
    assert!(
        RESOLVER_HOST_TABLE[14].note.contains("widget 伤害数据域"),
        "宿主 15 行域注记"
    );
    assert!(r.contains("其余宿主零串锚＝域归类登记不越证"), "不越证句");
}

// ── E13w 叶体 4+1 数值向量面（EV5 §7 机械对拍；调用点接线表，不接线） ──

#[test]
fn leaf_vector_wiring_e13w() {
    let r = load_summary_lf(SUM_R);
    // §7.1 push 恰 4 站（4 调 4 推 1:1）
    assert!(
        r.contains("恰 4 站＝['0x6f87abdd', '0x6f87ac9b', '0x6f87af3f', '0x6f87af49']（4 调 4 推对合＝callee ret 4 消费）"),
        "push 恰 4 站句"
    );
    assert_eq!(
        LEAF_M_PUSH_STATIONS,
        [0x6f87_abdd, 0x6f87_ac9b, 0x6f87_af3f, 0x6f87_af49],
        "push m=&slot3 四站"
    );
    // §7.2 call 四钉＋ac64 生成点 pin
    for (pin, bytes) in [
        ("[pin] 0x6f87ac67 = ", "e8c4f892ff"),
        ("[pin] 0x6f87acad = ", "e87ef892ff"),
        ("[pin] 0x6f87af44 = ", "e8e7f592ff"),
        ("[pin] 0x6f87af8f = ", "e89cf592ff"),
        ("[pin] 0x6f87ac64 = ", "8b5754"),
    ] {
        let l = line_with(&r, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert_eq!(
        LEAF_XFORM_CALL_STATIONS,
        [0x6f87_ac67, 0x6f87_acad, 0x6f87_af44, 0x6f87_af8f],
        "matrix_point_xform 调用站"
    );
    assert_eq!(
        LEAF_XFORM_CALL_STATIONS.len(),
        LEAF_M_PUSH_STATIONS.len(),
        "4 调 4 推 1:1"
    );
    assert_eq!(ST_LEAF_GENPT_LOAD, 0x6f87_ac64);
    // §7.3 平移列站参两钉（M=&slot5 对合）
    let tcall = line_with(&r, "[pin] 0x6f87b041 = ");
    assert!(tcall.contains("e88a0293ff"), "call 0x6f1ab2d0: {tcall}");
    let tm = line_with(&r, "[pin] 0x6f87afef = ");
    assert!(tm.contains("b9ac17bf6f"), "mov ecx,0x6fbf17ac: {tm}");
    assert_eq!(ST_LEAF_TRANSLATE_CALL, 0x6f87_b041);
    assert_eq!(ST_LEAF_TRANSLATE_M_SLOT5, 0x6f87_afef);
    assert_eq!(0x6fbf_17ac, SLOT5_ADDR, "M=&slot5 对合");
    assert!(
        r.contains(
            "实参 M=ecx=&slot5／v=edx=&[esp+0x3c]（EV4 §B v 载体勘正精化对合）＝纹理平移列累加"
        ),
        "b041 站参句"
    );
    // 四站接线表（站序对合＋出参/写回目的地）
    assert_eq!(LEAF_CALL_WIRING.len(), 4, "接线表 4 行");
    for (i, w) in LEAF_CALL_WIRING.iter().enumerate() {
        assert_eq!(w.station, LEAF_XFORM_CALL_STATIONS[i], "wiring[{i}] 站对合");
    }
    assert!(
        LEAF_CALL_WIRING[0].v_source.contains("[edi+0x54]"),
        "ac67 v 源＝生成点"
    );
    assert!(
        LEAF_CALL_WIRING[0].out_dest.contains("[esp+0x3c..0x44]")
            && LEAF_CALL_WIRING[0].out_dest.contains("start 端点出参缓冲"),
        "ac67 出参＝start 缓冲"
    );
    assert!(
        LEAF_CALL_WIRING[1].v_source.contains("+i×12"),
        "acad v＝折线点"
    );
    assert!(
        LEAF_CALL_WIRING[1].out_dest.contains("差分＝段向量"),
        "acad 段向量差分"
    );
    assert!(
        LEAF_CALL_WIRING[2].out_dest.contains("[esi+0xc..0x14]")
            && LEAF_CALL_WIRING[2].out_dest.contains("[rec+0x60..0x6b]"),
        "af44 双写"
    );
    assert!(
        LEAF_CALL_WIRING[3].out_dest.contains("[esi+edi*4-0xc..-4]"),
        "af8f 折线点列回写"
    );
    // 摘要接线行逐行抽样
    assert!(
        r.contains("站 ac67：m=&slot3(push@abdd) v=edx=[rec+0x54] ecx=前段预置出参 → ret eax=结果 12B 指针"),
        "§7.2 站 ac67 行"
    );
    assert!(
        r.contains("ecx=&[esp+0x34] → 结果与 [esp+0x3c] start 差分＝段向量（acb2..accb 面）"),
        "§7.2 站 acad 行"
    );
    assert!(
        r.contains("[esi+0xc..0x14]（esi=[edi+0x60]＝rec+0x60 域偏移 12B，af52/af5a）＋[rec+0x60..0x6b]（af60/af6b）"),
        "§7.2 站 af44 行"
    );
    assert!(
        r.contains("→ [esi+edi*4-0xc..-4]＝折线点列回写（af9c/afa5）"),
        "§7.2 站 af8f 行"
    );
    // 数值向量面定谳句（运行期数值＝消费窗按需口径维持）
    assert!(
        r.contains("数值向量面定谳＝四站出参/写回目的地全接线（上表）；运行期数值＝消费窗按需（EV3 §G 原口径维持）"),
        "定谳句"
    );
}

// ── E13x [dev+0x5c] 累计值读方链（EV6 §A 机械对拍；设备带＝登记面，产品不建模） ──

#[test]
fn draw_submit_counter_read_chain_e13x() {
    let s = load_summary_lf(SUM_S);
    // §1.1 写站双件（全设备带 disp-0x5c 恰两站）
    for (needle, bytes) in [
        ("f1.acc_base_5bc6: 0x6f0e5bc6 ", "[01415c]"),
        ("f1.acc_2nd_5bff: 0x6f0e5bff ", "[01465c]"),
    ] {
        let l = line_with(&s, needle);
        assert!(l.contains(bytes), "{needle}: {l}");
    }
    assert!(
        s.contains("设备带 [0x6f0e2db0,0x6f0f2000) disp-0x5c 站数 = 2（恰 5bc6/5bff 两站）"),
        "写站恰 2 句"
    );
    assert_eq!(ST_BASE_BODY_SECOND_ACC_ADD, 0x6f0e_5bff, "第二累加写站");
    assert_eq!(FN_DRAW_SUBMIT_SECOND_ACC, 0x6f0e_5bf0, "第二累加体");
    assert_eq!(
        0x6f0e_5c14u32 - FN_DRAW_SUBMIT_SECOND_ACC,
        36,
        "第二累加体 36B（[0x6f0e5bf0,0x6f0e5c14)）"
    );
    // §1.2 体形与 slot31 基表目标
    let body = line_with(&s, "体形 = a1→add [esi+0x5c]");
    assert!(
        body.contains("ret 0x14") && body.contains("inc [esi+0x64]"),
        "第二累加体形: {body}"
    );
    assert!(
        s.contains("基表 slot31 (+0x7c) = 0x6f0e5bf0（=FUN_6f0e5bf0）"),
        "slot31 基表目标句"
    );
    // §1.3 helper 双表静态初值（产品表＝摘要元组逐项对合）
    let tbl = line_with(&s, "tbl1[0x6fb665e8]");
    let (t1, rest) = tbl.split_once("tbl2").expect("双表同行");
    assert_eq!(
        parse_paren1_tuple(t1),
        TICK_DIVISOR_TABLE.to_vec(),
        "除数表 {tbl}"
    );
    assert_eq!(
        parse_paren1_tuple(rest),
        TICK_BASE_TABLE.to_vec(),
        "基表 {tbl}"
    );
    assert_eq!(ADDR_TICK_DIVISOR_TABLE, 0x6fb6_65e8, "除数表址");
    assert_eq!(ADDR_TICK_BASE_TABLE, 0x6fb6_6600, "基表址");
    assert_eq!(FN_TICK_NORM_HELPER, 0x6f0e_5b70, "helper 入口");
    assert_eq!(0x6f0e_5b97u32 - FN_TICK_NORM_HELPER, 39, "helper 39B");
    // §1.4 slot27 存值器＋slot28 增量累加（形逐句）
    assert!(
        s.contains(
            "FUN_6f0e5ba0 = push [esi+0x78]; push [esi+0x74]; call 5b70; add [esi+0x60]; inc [esi+0x64]"
        ),
        "slot28 形"
    );
    assert_eq!(FN_TICK_PAIR_STORE, 0x6f0e_5bd0, "slot27 存值器");
    assert_eq!(DEVICE_FIELD_TICK_PAIR_A, 0x74, "tick 对 a");
    assert_eq!(DEVICE_FIELD_TICK_PAIR_B, 0x78, "tick 对 b");
    assert_eq!(FN_TICK_DELTA_ACCUM, 0x6f0e_5ba0, "slot28 增量累加体");
    assert_eq!(0x6f0e_5bb6u32 - FN_TICK_DELTA_ACCUM, 22, "slot28 22B");
    // §1.5 滚动体＋快照窗映射
    let roll = line_with(&s, "形 = 8×[+0x54+i*4]→[+0x34+i*4]");
    assert!(roll.contains("[+0x58]←[+0x38]"), "滚动体形: {roll}");
    assert_eq!(FN_FRAME_STAT_ROLL, 0x6f0e_5b40, "滚动体入口");
    assert_eq!(0x6f0e_5b6au32 - FN_FRAME_STAT_ROLL, 42, "滚动体 42B");
    assert_eq!(ST_FRAME_STAT_ROLL_CALL, 0x6f0e_66da, "滚动体唯一 caller");
    let win = line_with(&s, "快照窗映射");
    for (off, role) in [
        (0x34u32, "帧时刻A"),
        (0x38, "帧计数"),
        (0x3c, "绘制提交量"),
        (0x40, "增量"),
        (0x44, "次数"),
        (0x48, "几何量"),
        (0x4c, "+0x6c 滚出"),
        (0x50, "世纪秒"),
    ] {
        let token = format!("+0x{off:x}={role}");
        assert!(win.contains(&token), "快照窗映射缺「{token}」: {win}");
    }
    assert_eq!(FRAME_STAT_SNAPSHOT_WINDOW.len(), 8, "快照窗八槽");
    for (i, slot) in FRAME_STAT_SNAPSHOT_WINDOW.iter().enumerate() {
        assert_eq!(slot.offset, 0x34 + 4 * i as u32, "快照窗[{i}] 偏移");
        assert!(!slot.role.is_empty(), "快照窗[{i}] 语义注记");
    }
    // 索引 2＝(0x3c−0x34)/4 机械推导
    assert_eq!(
        (FRAME_STAT_SNAPSHOT_WINDOW[2].offset - FRAME_STAT_SNAPSHOT_WINDOW[0].offset) / 4,
        FRAME_STAT_SNAPSHOT_INDEX_DRAW_SUBMIT as u32,
        "索引 2＝绘制提交量槽"
    );
    assert!(
        FRAME_STAT_SNAPSHOT_WINDOW[2].role.contains("绘制提交量"),
        "索引 2 槽语义"
    );
    // §1.6 帧调度体头段七站字节钉（产品站址＝摘要 pin 行逐站对合）
    assert_eq!(FN_FRAME_SCHEDULER_BODY, 0x6f0e_65a0, "帧调度体入口");
    assert_eq!(
        0x6f0e_66e8u32 - FN_FRAME_SCHEDULER_BODY,
        0x148,
        "帧调度体 328B"
    );
    for (station, bytes) in [
        (ST_FRAME_SCHED_FRAME_COUNT_INC, "ff4658"),
        (ST_FRAME_SCHED_TIME_TRUNC, "894654"),
        (ST_FRAME_SCHED_CENTISEC, "894670"),
        (ST_FRAME_SCHED_GEOM_RESET, "c7466800000000"),
        (ST_FRAME_SCHED_GEOM_ACC, "014668"),
        (ST_FRAME_SCHED_GEOM_READBACK, "8b4668"),
        (ST_FRAME_SCHED_GEOM_WRITEBACK, "894668"),
    ] {
        let needle = format!("0x{station:08x} [{bytes}] OK");
        assert!(s.contains(&needle), "头段站钉缺「{needle}」");
    }
    assert_eq!(FN_FRAME_TIME_QUERY, 0x6f0e_6da0, "时间查询体");
    assert_eq!(ADDR_FRAME_TIME_RING_HEAD, 0x6fb6_6648, "时间环头");
    assert_eq!(ADDR_FRAME_TIME_RING_ITEMS, 0x6fb6_6650, "时间环项");
    // 常量机械对拍（1.3f／0.005f 位型以 f32→f64 精确换算钉死）
    assert_eq!(ADDR_F32_1_3, 0x6f95_d804, "1.3f 常量址");
    assert_eq!(ADDR_F32_0_005, 0x6f95_be18, "0.005f 常量址");
    assert_eq!(1.3f32 as f64, 1.2999999523162842f64, "1.3f 十进制展开");
    assert_eq!(
        0.005f32 as f64, 0.004999999888241_291f64,
        "0.005f 十进制展开"
    );
    // §1.7 索引 getter＋公开 thunk（字节形与体长）
    assert!(
        s.contains("FUN_6f0e5b30 = mov eax,[ecx+eax*4+0x34]; ret 4（快照窗索引 0..7）"),
        "getter 形句"
    );
    assert_eq!(FN_FRAME_STAT_GETTER, 0x6f0e_5b30, "getter 入口");
    assert_eq!(0x6f0e_5b3eu32 - FN_FRAME_STAT_GETTER, 14, "getter 14B");
    assert_eq!(FN_FRAME_STAT_GETTER_THUNK, 0x6f0e_3510, "公开 thunk");
    assert_eq!(0x6f0e_351du32 - FN_FRAME_STAT_GETTER_THUNK, 13, "thunk 13B");
    assert_eq!(ST_GETTER_THUNK_CALL, 0x6f0e_3517, "thunk 内 call 站");
    // §1.8 E8 全谱恰 3 caller＋索引谱 {1,7,7}（站表＝摘要帧计数行机械解析）
    let cl = line_with(&s, "E8 callers = ");
    let callers: Vec<u32> = cl
        .split('\'')
        .filter(|t| t.starts_with("0x"))
        .map(|t| u32::from_str_radix(&t[2..], 16).expect("caller hex"))
        .collect();
    assert_eq!(callers.len(), 3, "E8 恰三 caller: {cl}");
    let prod_stations: Vec<u32> = FRAME_STAT_GETTER_CALLERS
        .iter()
        .map(|c| c.station)
        .collect();
    assert_eq!(prod_stations, callers, "caller 站序列对合");
    let prod_index: Vec<u8> = FRAME_STAT_GETTER_CALLERS.iter().map(|c| c.index).collect();
    assert_eq!(prod_index, vec![1, 7, 7], "索引谱 {{1,7,7}}");
    let spectrum = line_with(&s, "索引谱 = ");
    assert!(
        spectrum.contains("→1（") && spectrum.contains("→7（"),
        "索引谱句: {spectrum}"
    );
    // §1.9 FPS 显示链（格式串/节流门）
    assert!(
        s.contains("格式串 [0x6f994008] = ' FPS: %-4.1f'"),
        "FPS 格式串钉"
    );
    assert_eq!(ADDR_FPS_FORMAT_STRING, 0x6f99_4008, "FPS 格式串址");
    assert_eq!(ADDR_MEM_FORMAT_STRING, 0x6f99_4018, "mem 格式串址");
    assert_eq!(ADDR_F32_100_0, 0x6f95_17b8, "÷100.0f 常量址（索引 7 换算）");
    assert_eq!(FN_FPS_FORMAT, 0x6f12_05d4, "格式化体");
    assert_eq!(FPS_FORMAT_CAPACITY, 0x40, "格式化容量");
    assert_eq!(FPS_TEXT_FIELD_OFF, 0x148, "FPS 文本域");
    assert_eq!(ADDR_FPS_THROTTLE_GATE, 0x6fbe_6e4c, "节流门址");
    assert_eq!(ST_FPS_THROTTLE_WRITE, 0x6f3b_0c02, "节流门写站");
    assert_eq!(ST_FPS_THROTTLE_BRANCH_250MS, 0x6f3b_0c32, "250ms 分支站");
    assert_eq!(FPS_THROTTLE_LONG_MS, 10_000, "长节流 10s");
    assert_eq!(FPS_THROTTLE_SHORT_MS, 250, "短节流 250ms");
    assert!(s.contains("0x2710"), "摘要 10s 常量");
    // §1.10 索引 1 消费方（帧计数巡检节流器）
    let patrol = line_with(&s, "FUN_6f138ff0 = 0x6fbda4cc");
    assert!(
        patrol.contains("同帧去重") && patrol.contains("(15000)"),
        "巡检节流器行: {patrol}"
    );
    assert_eq!(ADDR_PATROL_LAST_FRAME_COUNT, 0x6fbd_a4cc, "上帧帧计数");
    assert_eq!(ADDR_PATROL_FRAME_COUNT_ACC, 0x6fbd_a4c8, "累加域");
    assert_eq!(ST_PATROL_FRAME_DEDUP_CMP, 0x6f13_9006, "同帧去重比对站");
    assert_eq!(ST_PATROL_GATE_15000, 0x6f13_9023, "15000 门站");
    assert_eq!(PATROL_GATE_THRESHOLD, 15_000, "门阈值 0x3a98");
    // §1.11 负结论＝索引 2 全 .text 零业务读方（生命周期单帧）
    assert!(
        s.contains("负结论：索引 2（绘制提交量快照 +0x3c）全 .text 零业务读方"),
        "索引 2 负结论句"
    );
}

// ── E13y 回调属主类 RTTI 三件（EV6 §B 机械对拍；登记面） ──

#[test]
fn callback_owner_classes_e13y() {
    let s = load_summary_lf(SUM_S);
    // §2.1 三体全长体界（产品表＝端点差机械自洽）
    assert!(
        s.contains("body1 [0x6f6b7310,0x6f6b7545) 565B／body2 [0x6f6246f0,0x6f62486a) 378B／body3 [0x6f624870,0x6f6249c7) 343B"),
        "三体全句"
    );
    assert_eq!(STRIP_CALLBACK_BODY_BOUNDS.len(), 3, "三体");
    for (i, b) in STRIP_CALLBACK_BODY_BOUNDS.iter().enumerate() {
        assert_eq!(b.end - b.begin, b.len, "body[{i}] 端点差＝体长");
    }
    assert_eq!(STRIP_CALLBACK_BODY_BOUNDS[0].len, 565, "body1 565B");
    assert_eq!(STRIP_CALLBACK_BODY_BOUNDS[1].len, 378, "body2 378B");
    assert_eq!(STRIP_CALLBACK_BODY_BOUNDS[2].len, 343, "body3 343B");
    // §2.2 关键站钉复钉（EV5 §E 站址）
    for (pin, bytes) in [
        ("f2.body1_vt7c: 0x6f6b7376 ", "[ff527c]"),
        ("f2.body2_vtb8: 0x6f62475d ", "[ff90b8000000]"),
        ("f2.body3_vtb8: 0x6f6248ba ", "[ff92b8000000]"),
        ("f2.body3_e4: 0x6f6248e8 ", "[8b80e4000000]"),
        ("f2.body1_e4: 0x6f6b73d8 ", "[8b80e4000000]"),
        ("f2.body1_v118: 0x6f6b741b ", "[ff9018010000]"),
        ("f2.body2_softadd: 0x6f624857 ", "[e874e1a2ff]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert_eq!(CB_CTX_ENDPOINT_DISPATCH_SLOT, 0x7c, "ctx 端点派发槽");
    assert_eq!(ST_CB_CTX_ENDPOINT_DISPATCH, 0x6f6b_7376, "派发站");
    // §2.3 句柄→agent→CUnit 取链（27B 体＋[agent+0x54]）
    assert!(
        s.contains("FUN_6f044150 27B＝句柄对→双表解析→[obj+0x54]"),
        "取链体标题句"
    );
    let h = line_with(&s, "[agent+0x54]＝CUnit 指针取链");
    assert!(h.contains("mov eax,[eax+0x54]"), "取链行: {h}");
    assert_eq!(ST_CB_AGENT_TO_UNIT, 0x6f04_4164, "agent+0x54 取站");
    assert_eq!(CA_FIELD_UNIT_PTR, 0x54, "CAgentBaseAbs CUnit 指针域");
    // §2.4 类标签与型签（LE dword 机械换字）
    let tags = line_with(&s, "'lga+' LE dword");
    assert!(
        tags.contains("0x2b61676c") && tags.contains("0x2b773375"),
        "标签行: {tags}"
    );
    assert_eq!(u32::from_le_bytes(*b"lga+"), TAG_CLASS_AGENT_BASE, "'lga+'");
    assert_eq!(
        u32::from_le_bytes(*b"aga+"),
        TAG_CLASS_AGENT_BASE_ALT,
        "'aga+'"
    );
    // 档面记法写 'u3sw+'（五字符），而 getter 立即数 0x2b773375 只有四字节＝"u3w+"
    // （LE 75 33 77 2b）——以字节为准（记法疑点，见任务记录勘正候选第 4 件）
    assert_eq!(
        u32::from_le_bytes(*b"u3w+"),
        TAG_UNIT_TYPE_SIGNATURE,
        "'u3w+' dword（档面记 'u3sw+'）"
    );
    assert_eq!(FN_UNIT_TYPE_SIGNATURE_GETTER, 0x6f66_7470, "型签 getter");
    // §2.6 取点接口类 CUnit RTTI＋槽谱（七槽逐行对合）
    assert!(
        s.contains("vftable 0x6fa4a704／COL 0x6fac2c58／TD .?AVCUnit@@；槽谱："),
        "CUnit RTTI 行"
    );
    assert_eq!(RTTI_CUNIT_VFTABLE, 0x6fa4_a704, "CUnit vftable");
    assert_eq!(RTTI_CUNIT_COL, 0x6fac_2c58, "CUnit COL");
    assert_eq!(RTTI_CUNIT_TD, 0x6fba_dc1c, "CUnit TD");
    assert_eq!(CUNIT_VT_SLOT_SPECTRUM.len(), 7, "CUnit 七槽");
    for row in CUNIT_VT_SLOT_SPECTRUM {
        let needle = format!(
            "+0x{:x}（slot {}）= 0x{:08x}",
            row.slot,
            row.slot / 4,
            row.target
        );
        assert!(s.contains(&needle), "CUnit 槽行缺「{needle}」");
    }
    assert_eq!(
        CUNIT_VT_SLOT_SPECTRUM[4].target, FN_UNIT_POSITION_PROVIDER,
        "槽 46＝位置提供者"
    );
    assert!(
        s.contains("槽46 体 = lea eax,[ecx+0x164]"),
        "位置提供者体句"
    );
    assert_eq!(FN_UNIT_POSITION_PROVIDER, 0x6f66_8da0, "位置提供者体");
    assert_eq!(UNIT_POSITION_MEMBER_OFF, 0x164, "内联成员偏移");
    assert_eq!(FN_CB_UNIT_VALIDITY_GATE, 0x6f66_7a80, "有效性门");
    assert_eq!(ST_UNIT_FLAG_GATE, 0x6f66_7ac0, "单元旗门站");
    assert_eq!(
        0x6f66_7ad7u32 - FN_CB_UNIT_VALIDITY_GATE,
        0x57,
        "有效性门 87B"
    );
    // §2.7 中间解析类 CAgentBaseAbs（双标签构造站三钉）
    assert!(
        s.contains("vftable 0x6f95288c／COL 0x6fa6c50c／TD .?AVCAgentBaseAbs@@"),
        "CAgentBaseAbs RTTI 行"
    );
    assert_eq!(RTTI_CAGENTBASEABS_VFTABLE, 0x6f95_288c, "CA vftable");
    assert_eq!(RTTI_CAGENTBASEABS_COL, 0x6fa6_c50c, "CA COL");
    assert_eq!(ADDR_CA_AGENT_BASE_RTTI_NAME, 0x6fb7_a624, "池标签串");
    for (pin, bytes) in [
        ("f2.ctor_vft: 0x6f03a1cb ", "[c7038c28956f]"),
        ("f2.ctor_tag1: 0x6f03a1e7 ", "[c7400c6c67612b]"),
        ("f2.ctor_tag2: 0x6f03a1ee ", "[c740106167612b]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert_eq!(ST_CA_TOR_VFTABLE_WRITE, 0x6f03_a1cb, "vftable 写站");
    assert_eq!(ST_CA_TOR_TAG_AGENT, 0x6f03_a1e7, "首标签写站");
    assert_eq!(ST_CA_TOR_TAG_AGENT_ALT, 0x6f03_a1ee, "次标签写站");
    assert_eq!(ST_CA_TOR2_TAG_WRITE, 0x6f03_a383, "第二构造通道站");
    // c7400c 6c67612b 尾段＝'lga+' LE 四字节（字节级机械核对）
    assert_eq!(le_u32("6c67612b"), TAG_CLASS_AGENT_BASE, "构造站标签字节");
    assert_eq!(
        le_u32("6167612b"),
        TAG_CLASS_AGENT_BASE_ALT,
        "构造站次标签字节"
    );
    // §2.8 body1 语义结构句
    assert!(
        s.contains(
            "= 两句柄对解析→FUN_6f667a80 校验→edx=[edi]→call [edx+0x7c](ctx,src,&start,dst,&end)"
        ),
        "body1 结构句"
    );
    // 业务名定谳在详情档 §B（业务名句），摘要只承载结构面
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("业务名定谳＝单位挂接端点供给回调族"),
        "业务名定谳句（单位挂接端点供给回调族）"
    );
}

// ── E13z resolver 16 宿主→八族 RTTI 归类（EV6 §C 机械对拍；登记面） ──

#[test]
fn resolver_host_families_e13z() {
    let s = load_summary_lf(SUM_S);
    let doc = load_summary_lf(DOC_E0313);
    assert!(s.contains("八族 RTTI 定名表："), "八族表题");
    assert_eq!(RESOLVER_HOST_FAMILIES.len(), 8, "八族");
    assert_eq!(RESOLVER_HOST_TABLE.len(), 16, "16 宿主");
    for f in RESOLVER_HOST_FAMILIES {
        let rtti_needle = format!(".?AV{}@@", f.rtti);
        assert!(s.contains(&rtti_needle), "族 RTTI 缺「{rtti_needle}」");
        let body_needle = format!("安装壳 0x{:08x} → body", f.body_shell);
        assert!(s.contains(&body_needle), "body 壳缺「{body_needle}」");
        let null_needle = format!("安装壳 0x{:08x} → NULL", f.null_shell);
        assert!(s.contains(&null_needle), "NULL 壳缺「{null_needle}」");
        let slot_needle = format!("slot 0x{:08x}", f.body_slot);
        assert!(s.contains(&slot_needle), "body 槽缺「{slot_needle}」");
        let null_slot = format!("slot 0x{:08x}", f.null_slot);
        assert!(s.contains(&null_slot), "NULL 槽缺「{null_slot}」");
        // 槽对相邻＝vt+0x9c／vt+0xa0 八表全对合（机械推导）
        assert_eq!(f.null_slot - f.body_slot, 4, "{} 槽对相邻", f.rtti);
        // COL 在详情档 §C 表（摘要不录）
        let col_needle = format!("0x{:08x}", f.col);
        assert!(doc.contains(&col_needle), "COL 缺「{col_needle}」");
        // 宿主表：每族恰两行（body/NULL 壳各一）且族名列一致
        let hosts: Vec<u32> = RESOLVER_HOST_TABLE
            .iter()
            .filter(|h| h.family == f.rtti)
            .map(|h| h.host)
            .collect();
        assert_eq!(
            hosts,
            vec![f.body_shell, f.null_shell],
            "{} 宿主两行（body/null 壳序）",
            f.rtti
        );
    }
    // 每宿主族名∈八族全表（闭包）
    for h in RESOLVER_HOST_TABLE {
        assert!(
            RESOLVER_HOST_FAMILIES.iter().any(|f| f.rtti == h.family),
            "宿主 0x{:08x} 族名「{}」未定名",
            h.host,
            h.family
        );
    }
    // 安装协议＋共享前驱
    assert!(
        s.contains(
            "安装协议 = FUN_6f76f5a0(ecx=目标句柄 [this+off], edx=回调体/NULL, 栈=父对象 this)"
        ),
        "安装协议句"
    );
    assert_eq!(
        PANEL_INSTALL_OFFSETS,
        [0x78, 0xb4, 0xa0],
        "目标句柄域三偏移"
    );
    assert!(
        s.contains("共享前驱 0x6f6b2b50（八表 body 槽前一槽同值）＝撤销/基座函数（登记面）"),
        "共享前驱句"
    );
    assert_eq!(FN_INSTALL_SLOT_SHARED_PRED, 0x6f6b_2b50, "共享前驱体");
    // 域归类定谳（EV5「不越证」销案）
    assert!(
        doc.contains("域归类定谳＝八族全为弹道/特效闪电族"),
        "域归类定谳句"
    );
}

// ── E13aa slot13 GL 体界勘正＋主窗创建体 hWnd 写站（EV6 §D 机械对拍） ──

#[test]
fn gl_slot13_body_bounds_e13aa() {
    let s = load_summary_lf(SUM_S);
    for (pin, bytes) in [
        ("f4.ret13: 0x6f0e74d7 ", "[c20400]"),
        ("f4.wincall: 0x6f0e750d ", "[e8fe070000]"),
        ("f4.hwnd_write: 0x6f0e7512 ", "[898778050000]"),
        ("f4.winflag: 0x6f0e7501 ", "[c7056c54bc6f01000000]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    assert!(
        s.contains("体界 [0x6f0e7440,0x6f0e74da)＝154B 实体；74da..df＝int3×6 填充"),
        "体界句"
    );
    // 体界机械自洽
    assert_eq!(GL_SLOT13_BODY_BEGIN, 0x6f0e_7440);
    assert_eq!(GL_SLOT13_BODY_END, 0x6f0e_74da);
    assert_eq!(
        GL_SLOT13_BODY_END - GL_SLOT13_BODY_BEGIN,
        GL_SLOT13_BODY_LEN
    );
    assert_eq!(GL_SLOT13_BODY_LEN, 154, "实体 154B");
    assert_eq!(ST_GL_SLOT13_RET4, 0x6f0e_74d7, "ret 4 站");
    // EV5 记法「157B」＝含尾填充（勘正候选归 EV5 归属窗；端点为准）
    assert_ne!(157u32, GL_SLOT13_BODY_LEN, "EV5 157B 记法 vs 实体 154B");
    // 产品命名表 slot13 行＝实体界锚
    let row = DEVICE_VT_SLOT_RESOLVE
        .iter()
        .find(|r| r.slot == 0x34)
        .expect("slot13 行");
    assert_eq!(row.gl, GL_SLOT13_BODY_BEGIN, "slot13 GL 体界锚");
    assert!(row.note.contains("154B"), "slot13 注记含实体 154B");
    // 主窗创建体：call 站＋脏旗＋hWnd 写站（写站字节解码＝disp32 即 hWnd 域）
    assert_eq!(
        FN_MAIN_WINDOW_CREATE_BODY, 0x6f0e_74e0,
        "主窗创建体（prologue 55 8b ec 53）"
    );
    assert_eq!(ST_MAIN_WINDOW_CREATE_CALL, 0x6f0e_750d, "主窗创建 call 站");
    assert_eq!(ST_MAIN_WINDOW_FLAG_SET, 0x6f0e_7501, "脏旗写站");
    assert_eq!(ADDR_MAIN_WINDOW_FLAG, 0x6fbc_546c, "脏旗址");
    assert_eq!(le_u32("6c54bc6f"), ADDR_MAIN_WINDOW_FLAG, "脏旗址字节解码");
    assert_eq!(le_u32("01000000"), 1, "置 1 值");
    assert_eq!(ST_DEVICE_HWND_WRITE, 0x6f0e_7512, "hWnd 写站");
    // `89 87 <disp32>`：modrm 0x87＝mod10/reg eax/rm edi，disp32＝DEVICE_FIELD_HWND_GL
    assert_eq!(
        le_u32("78050000"),
        DEVICE_FIELD_HWND_GL,
        "写站 disp32＝+0x578"
    );
    assert_eq!(le_u32("74050000"), DEVICE_FIELD_HWND_D3D, "D3d 域 +0x574");
    assert!(
        s.contains("mov [edi+0x578],eax（站 0x6f0e7512＝slot9 hWnd 域写方新锚）"),
        "写方新锚句"
    );
}

// ── E13ab slot5 尾段站表（EV6 §E 机械对拍；不接线登记面） ──

#[test]
fn strip_tail_stations_e13ab() {
    let s = load_summary_lf(SUM_S);
    // 摘要 §5 十二站字节钉逐行对合
    for row in TAIL_STATION_ROLES {
        let needle = format!("0x{:08x} [{}] OK", row.station, row.bytes);
        assert!(s.contains(&needle), "尾段站钉缺「{needle}」");
    }
    assert_eq!(TAIL_STATION_ROLES.len(), 12, "尾段十二站");
    // 站序＝条带体出现序（严格递增）
    for w in TAIL_STATION_ROLES.windows(2) {
        assert!(
            w[0].station < w[1].station,
            "站序递增进: {:08x}",
            w[0].station
        );
    }
    // 窗端点：摘要记法「245B」与端点差 0x197(407B) 不符＝记法勘正候选（以端点为界）
    assert_eq!(STRIP_TAIL_BEGIN, 0x6f87_ada8);
    assert_eq!(STRIP_TAIL_END, 0x6f87_af3f);
    assert_eq!(STRIP_TAIL_END - STRIP_TAIL_BEGIN, 0x197, "端点差");
    assert_eq!(0x197u32, 407);
    assert_ne!(0x197u32, 245, "摘要「245B」记法与端点差不等（登记候选）");
    assert!(s.contains("245B"), "摘要记法原文在档");
    // 站址落窗内（首站＝第二顶点行 ade0，末站＝出口装载 af3f）
    assert!(TAIL_STATION_ROLES[0].station > STRIP_TAIL_BEGIN);
    assert_eq!(
        TAIL_STATION_ROLES[11].station, STRIP_TAIL_END,
        "末站＝出口装载"
    );
    // 段循环回边：rel32 字节解码→目标站（0f82 rel32，6B 指令）
    let gate = TAIL_STATION_ROLES[8];
    assert_eq!(gate.station, 0x6f87_af2f, "循环门站");
    assert_eq!(gate.bytes, "0f825ffdffff", "循环门字节");
    // rel32 取字节串第 5 字符起（opcode `0f 82` 占前两字节＝四字符）
    let rel = le_u32(&gate.bytes[4..]) as i32;
    let target = (gate.station as i32 + 6) + rel;
    assert_eq!(
        target as u32, ST_TAIL_LOOP_BACK_TARGET,
        "回边目标 0x6f87ac94"
    );
    // 游标步长：83 44 24 10 18＝add [esp+0x10],0x18（imm 0x18＝24B＝2 顶点）
    let cursor = TAIL_STATION_ROLES[5];
    assert_eq!(cursor.station, 0x6f87_aed2, "游标推进站");
    assert_eq!(cursor.bytes, "8344241018");
    let imm = u8::from_str_radix(&cursor.bytes[8..10], 16).expect("imm");
    assert_eq!(imm as u32, TAIL_CURSOR_STRIDE, "游标步长");
    assert_eq!(TAIL_CURSOR_STRIDE, 2 * 12, "24B＝2 顶点");
    // 出口装载：mov edx,[edi+0x54]／mov esi,[edi+0x60] 与 M 实参 push imm32
    assert_eq!(TAIL_STATION_ROLES[9].bytes, "8b5754", "edx=[edi+0x54]");
    assert_eq!(TAIL_STATION_ROLES[10].bytes, "8b7760", "esi=[edi+0x60]");
    assert_eq!(le_u32("4c17bf6f"), SLOT3_ADDR, "push imm32＝&slot3");
    assert_eq!(
        ST_TAIL_FOLD_CURSOR_COPY_END - ST_TAIL_FOLD_CURSOR_COPY,
        0x10,
        "折叠点游标拷贝段 16B"
    );
    // 摘要尾段语义句（±支双顶点写入＋游标＋循环门）
    assert!(
        s.contains("＝+支（pos+normal×w×0.5，movq 站 0x6f87aeaa/aeba）＋−支（pos−normal×w×0.5，0x6f87af04/af13）"),
        "±支语义句"
    );
    assert!(
        s.contains("每迭代两 12B 顶点写 [vc+edx-0xc..0)+[vc+edx..+0xc)"),
        "顶点对写入句"
    );
}

// ── E13ac 宽度域读站五站定性（EV6 §F 机械对拍；载体＝fx_env::lightning） ──

#[test]
fn width_read_station_roles_e13ac() {
    let s = load_summary_lf(SUM_S);
    for (pin, bytes) in [
        ("f6.a312: 0x6f87a312 ", "[8b461c]"),
        ("f6.a312_test: 0x6f87a318 ", "[85c0]"),
        ("f6.a312_jne: 0x6f87a31a ", "[750c]"),
        ("f6.ad58: 0x6f87ad58 ", "[f30f10471c]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    // 五站定性汇总句
    assert!(
        s.contains("五站定性汇总：a312=缺省门读／ad58=首行半宽基／ade0=第二行负向半宽／ae61=+支顶点／aebe=−支顶点"),
        "五站定性汇总句"
    );
    // 单源派生：地址数组＝行表 station 列（不复制第二份地址）
    assert_eq!(WIDTH_READ_STATION_ROLES.len(), 5, "读站五行");
    assert_eq!(
        WIDTH_READ_STATIONS.to_vec(),
        WIDTH_READ_STATION_ROLES
            .iter()
            .map(|r| r.station)
            .collect::<Vec<u32>>(),
        "地址数组＝行表派生"
    );
    assert_eq!(
        WIDTH_READ_STATIONS,
        [
            0x6f87_a312,
            0x6f87_ad58,
            0x6f87_ade0,
            0x6f87_ae61,
            0x6f87_aebe
        ],
        "读站五站"
    );
    // 逐站字节钉＝摘要 pin（a312 单值读，后四站同 width 读指令）
    assert_eq!(WIDTH_READ_STATION_ROLES[0].bytes, "8b461c", "a312 字节");
    for (i, row) in WIDTH_READ_STATION_ROLES.iter().enumerate().skip(1) {
        assert_eq!(row.bytes, "f30f10471c", "读站[{i}] movss [edi+0x1c]");
        assert!(s.contains(&format!("0x{:08x} [{}] OK", row.station, row.bytes)));
    }
    // 逐站定性关键词
    for (i, key) in [
        "缺省宽度门读",
        "首行半宽基",
        "第二顶点行负向半宽",
        "+支顶点",
        "−支顶点",
    ]
    .iter()
    .enumerate()
    {
        assert!(
            WIDTH_READ_STATION_ROLES[i].role.contains(key),
            "读站[{i}] 定性缺「{key}」: {}",
            WIDTH_READ_STATION_ROLES[i].role
        );
    }
    // 缺省宽度门三站（test/jne/缺省自算支）＋jne rel8 解码落支
    assert_eq!(ST_WIDTH_DEFAULT_GATE_TEST, 0x6f87_a318, "test 站");
    assert_eq!(ST_WIDTH_DEFAULT_GATE_JNE, 0x6f87_a31a, "jne 站");
    assert_eq!(ST_WIDTH_DEFAULT_BRANCH, 0x6f87_a31c, "缺省自算支");
    // `75 0c`：rel8＝+12 ⇒ jne 目标＝jne 站＋2＋12（＝≠0 支）；**缺省支＝fall-through**
    // （jne 不跳即落入 0x6f87a31c，与摘要 §6「test→0 走缺省支（0x6f87a31c push edi…）」同义；
    //   jne 落点本身是 taken 支，不是缺省支）
    let jne = "750c";
    let rel8 = i8::from_str_radix(&jne[2..], 16).expect("rel8");
    assert_eq!(rel8, 0x0c, "rel8 字节解码");
    assert_eq!(
        ST_WIDTH_DEFAULT_GATE_JNE + 2,
        ST_WIDTH_DEFAULT_BRANCH,
        "缺省支＝jne fall-through 下一条"
    );
    assert_eq!(
        ST_WIDTH_DEFAULT_GATE_JNE + 2 + rel8 as u32,
        ST_WIDTH_DEFAULT_BRANCH + 0x0c,
        "jne taken 目标＝缺省支以远 12B"
    );
    // 缺省语义定谳句（[esi+0x1c]==0 才自算）
    assert!(
        s.contains("a312 ∈ 创建体 FUN_6f87a1f0＝缺省宽度门"),
        "缺省门归属句"
    );
    assert!(
        s.contains("test→0 走缺省支（0x6f87a31c push edi; lea ecx,[esi+0x10]…）≠0 用预置宽"),
        "缺省门分支句"
    );
    // 写侧站表对指（本线读出侧＝另模块 TAIL_STATION_ROLES）
    assert!(
        WIDTH_READ_STATION_ROLES[2]
            .role
            .contains("[eax+ecx+0xc/0x10/0x14]"),
        "第二顶点行写出侧交叉"
    );
}

// ── E13ad 共享前驱体（slot38）＋安装体全形（EV7 §A 机械对拍；载体＝fx_env::lightning） ──

#[test]
fn install_protocol_slot38_e13ad() {
    let s = load_summary_lf(SUM_T);
    // 逐站 pin＝摘要 §1.1（前驱体十一站＋安装体七站＋装配体三站＋sister 三站）
    for (pin, bytes) in [
        ("f1.st_vt88: 0x6f6b2b5a ", "[ff9088000000]"),
        ("f1.st_cmpm1: 0x6f6b2b62 ", "[83ffff]"),
        ("f1.st_settle: 0x6f6b2b73 ", "[e868b30b00]"),
        ("f1.st_vt94: 0x6f6b2b7c ", "[8b8094000000]"),
        ("f1.st_call94: 0x6f6b2b82 ", "[ffd0]"),
        ("f1.st_cmovs: 0x6f6b2b92 ", "[0f48c8]"),
        ("f1.st_sister: 0x6f6b2ba2 ", "[e8d9c90b00]"),
        ("f1.inst_push_ctx: 0x6f76f5a3 ", "[ff7508]"),
        ("f1.inst_push_edx: 0x6f76f5a6 ", "[52]"),
        ("f1.inst_push_ecx: 0x6f76f5a7 ", "[51]"),
        ("f1.inst_getter: 0x6f76f5a8 ", "[e8b371ffff]"),
        ("f1.inst_asm: 0x6f76f5af ", "[e84cbc1000]"),
        ("f1.inst_ret: 0x6f76f5b5 ", "[c20400]"),
        ("f1.asm_rec: 0x6f87b20d ", "[8b7510]"),
        ("f1.asm_slot1: 0x6f87b213 ", "[89b088000000]"),
        ("f1.asm_slot2: 0x6f87b219 ", "[899084000000]"),
        ("f1.sis_asm: 0x6f76f593 ", "[e848bc1000]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    // 产品站表逐行对合（SHARED_PRED_STATIONS 站址/字节/角色三列）
    assert_eq!(SHARED_PRED_STATIONS.len(), 11, "前驱体十一站");
    assert_eq!(SHARED_PRED_STATIONS[0].station, 0x6f6b_2b5a);
    assert_eq!(
        SHARED_PRED_STATIONS[0].bytes, "ff9088000000",
        "slot34 取 id"
    );
    assert_eq!(SHARED_PRED_STATIONS[1].bytes, "83ffff", "cmp −1 门");
    assert_eq!(
        SHARED_PRED_STATIONS[9].bytes, "884dff",
        "夹取后字节存 [ebp-1]"
    );
    assert_eq!(
        SHARED_PRED_STATIONS[10].station, 0x6f6b_2ba2,
        "sister 壳末站"
    );
    // rel32 机械解码（期望值独立预推，不取自实现输出）
    // settle: e8 68 b3 0b 00 → rel=0x000bb368；0x6f6b2b73+5+0xbb368=0x6f76dee0
    let settle_rel = le_u32("68b30b00");
    assert_eq!(
        0x6f6b_2b73 + 5 + settle_rel,
        FN_SHARED_PRED_SETTLE,
        "settle rel32→0x6f76dee0"
    );
    // sister: e8 d9 c9 0b 00 → rel=0x000bc9d9；0x6f6b2ba2+5+0xbc9d9=0x6f76f580
    let sister_rel = le_u32("d9c90b00");
    assert_eq!(
        SHARED_PRED_STATIONS[10].station + 5 + sister_rel,
        0x6f76_f580,
        "sister rel32→0x6f76f580"
    );
    // 安装体 getter: e8 b3 71 ff ff → rel=0xffff71b3(−0x8e4d)；0x6f76f5a8+5−0x8e4d=0x6f766760
    let getter_rel = le_u32("b371ffff") as i32;
    assert_eq!(
        (ST_INSTALL_BODY_GETTER_CALL as i64) + 5 + getter_rel as i64,
        0x6f76_6760_i64,
        "getter rel32→0x6f766760"
    );
    // 安装体 asm: e8 4c bc 10 00 → rel=0x0010bc4c；0x6f76f5af+5+0x10bc4c=0x6f87b200
    let asm_rel = le_u32("4cbc1000");
    assert_eq!(
        ST_INSTALL_BODY_ASM_CALL + 5 + asm_rel,
        0x6f87_b200,
        "asm rel32→0x6f87b200"
    );
    // 安装体逐站与 ret 4（ret 0x0400＝清 1 栈参＝父 this）
    assert_eq!(ST_INSTALL_BODY_PUSH_CTX, 0x6f76_f5a3);
    assert_eq!(ST_INSTALL_BODY_PUSH_EDX, 0x6f76_f5a6);
    assert_eq!(ST_INSTALL_BODY_PUSH_ECX, 0x6f76_f5a7);
    assert_eq!(
        ST_INSTALL_BODY_MOVECX, 0x6f76_f5ad,
        "getter 返回→ecx（管理器 this）"
    );
    assert_eq!(ST_INSTALL_BODY_RET, 0x6f76_f5b5);
    // ret 4＝c2 04 00（imm16 LE＝0x0004＝清 1 栈参＝父 this）
    let ret_bytes = [0xc2u8, 0x04, 0x00];
    assert_eq!(
        u16::from_le_bytes([ret_bytes[1], ret_bytes[2]]),
        4,
        "ret 4＝清 1 栈参"
    );
    // 安装协议栈参机械推导：push 序 [父this]→[edx]→[ecx] ⇒ callee 视角
    // [ebp+8]=最后 push 的 ecx＝记录索引、[ebp+0xc]=edx＝回调、[ebp+0x10]=父 this＝ctx
    // （与摘要 §1.5「mov esi,[ebp+0x10]（ctx）」转录对合）
    let push_order = ["ctx父this", "edx回调", "ecx索引"]; // push 时间序
    let callee_view: Vec<&str> = push_order.iter().rev().copied().collect();
    assert_eq!(
        callee_view[0], "ecx索引",
        "[ebp+8]＝记录索引（最后 push 最先）"
    );
    assert_eq!(callee_view[1], "edx回调", "[ebp+0xc]＝回调体");
    assert_eq!(
        callee_view[2], "ctx父this",
        "[ebp+0x10]＝ctx（装配体 mov esi,[ebp+0x10]）"
    );
    // 装配体双域句：{+0x88=ctx,+0x84=callback}＝asm_slot1/asm_slot2 字节
    // （89 b0 88 00 00 00＝mov [eax+0x88],esi；89 90 84 00 00 00＝mov [eax+0x84],edx）
    assert_eq!(ST_ASM200_CTX_LOAD, 0x6f87_b20d, "装配体 ctx 装载站");
    // 跨模块对合：装配体写站＝lightning_strip 既有 ST_ASM_INDEXED_CTX/CB
    assert_eq!(ST_ASM_INDEXED_CTX, 0x6f87_b213, "[rec+0x88]=ctx 写站");
    assert_eq!(ST_ASM_INDEXED_CB, 0x6f87_b219, "[rec+0x84]=callback 写站");
    assert_eq!(
        ASM_INDEXED_CALLER,
        ST_INSTALL_BODY_ASM_CALL + 0,
        "装配体唯一 E8 caller＝安装体 asm 站"
    );
    assert_eq!(
        FN_ASM_INDEXED_CALLER_HOST, 0x6f76_f5a0,
        "安装体＝柄壳族宿主"
    );
    assert_eq!(FN_INSTALL_SLOT_BODY, 0x6f76_f5a0, "安装体常量对合");
    // TLS 单例（EV7 §1.4）
    assert_eq!(FN_TLS_SINGLETON_CONST, 0x6f77_0f50, "TLS 单例常量体");
    assert_eq!(ADDR_TLS_MANAGER_SINGLETON, 0x6fbee_150, "单例址");
    assert_eq!(
        FN_MANAGER_LAZY_CTOR, 0x6f87_9fa0,
        "管理器惰建 ctor（12 dword 清零）"
    );
    // dword 引用九站全 .rdata（EV7 §1.2）：首站＝CRope@@ 基表+0x98，余八站＝八族主表 +0x98
    assert_eq!(SHARED_PRED_DWORD_REFS.len(), 9, "dword 九站");
    assert_eq!(VT_CROPE_BASE, 0x6f9b_618c, "CRope@@ 基表");
    assert_eq!(
        VT_CROPE_BASE + 0x98,
        SHARED_PRED_DWORD_REFS[0],
        "基表 +0x98 站"
    );
    for (i, row) in FAMILY_VT_TABLE_ROWS.iter().enumerate() {
        assert_eq!(
            row.base + 0x98,
            SHARED_PRED_DWORD_REFS[i + 1],
            "族[{}]{}/主表 +0x98 站",
            i,
            row.family
        );
    }
    // slot38 共享前驱跨模块对合（八表同值 0x6f6b2b50）
    assert_eq!(
        FAMILY_VT_SLOT38_SHARED_PRED, FN_INSTALL_SLOT_SHARED_PRED,
        "slot38＝前驱体"
    );
    // sister 壳 E8 全谱恰 2 站（EV7 §1.6）
    assert_eq!(
        SISTER_SHELL_E8_CALLERS,
        [0x6f1f_5e76, 0x6f6b_2ba2],
        "sister E8 谱"
    );
    // 索引式 Color setter 写站（[rec+0x38] 色域＝0x6f87b1ef）
    assert_eq!(ST_COLOR_SETTER_INDEXED_WRITE, 0x6f87_b1ef, "setter 写站");
    // 摘要语义句
    assert!(
        s.contains("语义：esi=this → call [this->vft+0x88]（槽34 取记录 id）→ cmp −1 门"),
        "前驱体语义句"
    );
    assert!(
        s.contains("实参 = (ecx=记录索引, edx=回调体/NULL, 栈=父对象 this)"),
        "安装协议三参句"
    );
    assert!(
        s.contains("[ctx->表[index]] → [rec+0x88]=ctx（父 this）；[rec+0x84]=callback；ret 0xc"),
        "装配体双域句"
    );
}

// ── E13ae CAgentBaseAbs+0x54 写方族（EV7 §B 机械对拍；引用计数对象指针定性） ──

#[test]
fn ca_unit_ptr_refcount_setter_e13ae() {
    let s = load_summary_lf(SUM_T);
    // 逐站 pin＝摘要 §2
    for (pin, bytes) in [
        ("f2.ctor54: 0x6f039d91 ", "[c7465400000000]"),
        ("f2.test: 0x6f03aa56 ", "[85c0]"),
        ("f2.inc: 0x6f03aa61 ", "[ff4004]"),
        ("f2.zero: 0x6f03aa5a ", "[894154]"),
        ("f2.set: 0x6f03aa64 ", "[894154]"),
        ("f2.ret: 0x6f03aa5e ", "[c20400]"),
        ("f2.thunk_tag: 0x6f03a393 ", "[8b4e10]"),
        ("f2.thunk_lookup: 0x6f03a396 ", "[e8454effff]"),
        ("f2.thunk_call: 0x6f03a39e ", "[e8ad060000]"),
        ("f2.thunk_ret: 0x6f03a3a4 ", "[c3]"),
        ("f2.slot12_jmp: 0x6f03a8b0 ", "[e9dbfaffff]"),
        ("f2.f8_tag: 0x6f03a3b7 ", "[8b5608]"),
        ("f2.f8_fwd: 0x6f03a433 ", "[8b4954]"),
        ("f2.f8_fwd2: 0x6f03a43e ", "[ff5018]"),
        ("f2.rb_or: 0x6f046419 ", "[83495402]"),
        ("f2.rb_and: 0x6f046421 ", "[836154fd]"),
        ("f2.rb2_or: 0x6f046446 ", "[834a5402]"),
        ("f2.rb2_and: 0x6f04644e ", "[836254fd]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    // 写方全谱 E8 恰 4 站（EV7 §2.6 摘要行机械解析）
    let callers = line_with(&s, "FUN_6f03aa50 callers =");
    for w in CA_UNIT_PTR_E8_WRITERS {
        assert!(
            callers.contains(&format!("'0x{:08x}'", w)),
            "写方站 0x{w:08x} ∈ 全谱: {callers}"
        );
    }
    assert_eq!(CA_UNIT_PTR_E8_WRITERS.len(), 4, "E8 写方恰 4 站");
    assert_eq!(
        CA_UNIT_PTR_E8_WRITERS[3], ST_CA_SLOT12_SETTER_CALL,
        "末站＝槽12 thunk setter call"
    );
    // rel32 机械解码：slot12 E9 尾跳 e9 db fa ff ff → rel=0xfffffadb(−0x525)
    // 0x6f03a8b0+5−0x525=0x6f03a390＝thunk 体
    let jmp_rel = le_u32("dbfaffff") as i32;
    assert_eq!(
        (FN_CA_SLOT12_THUNK_JMP as i64) + 5 + jmp_rel as i64,
        FN_CA_SLOT12_THUNK_BODY as i64,
        "slot12 E9 尾跳→0x6f03a390"
    );
    assert_eq!(FN_CA_SLOT12_THUNK_JMP, 0x6f03_a8b0, "vt+0x30 槽值");
    assert_eq!(CA_SLOT12_OFFSET, 0x30, "slot12 偏移");
    assert_eq!(CA_SLOT8_OFFSET, 0x20, "slot8 偏移");
    assert_eq!(CA_SLOT6_FORWARD_OFFSET, 0x18, "槽6 转发偏移");
    // thunk_lookup rel32：e8 45 4e ff ff → −0xb1bb；0x6f03a396+5−0xb1bb=0x6f02f1e0
    let lookup_rel = le_u32("454effff") as i32;
    assert_eq!(
        (ST_CA_SLOT12_LOOKUP as i64) + 5 + lookup_rel as i64,
        0x6f02_f1e0_i64,
        "thunk lookup→FUN_6f02f1e0"
    );
    // thunk setter call rel32：e8 ad 06 00 00 → +0x6ad；0x6f03a39e+5+0x6ad=0x6f03aa50
    let setcall_rel = le_u32("ad060000");
    assert_eq!(
        ST_CA_SLOT12_SETTER_CALL + 5 + setcall_rel,
        FN_CA_UNIT_PTR_SETTER,
        "thunk→setter"
    );
    assert_eq!(FN_CA_UNIT_PTR_SETTER, 0x6f03_aa50, "setter 入口");
    // setter 逐站（test→inc/zero→set→ret 四支站）
    assert_eq!(ST_CA_UNIT_PTR_TEST, 0x6f03_aa56, "test 站");
    assert_eq!(ST_CA_UNIT_PTR_INC_REFCNT, 0x6f03_aa61, "inc [eax+4] 站");
    assert_eq!(ST_CA_UNIT_PTR_ZERO_WRITE, 0x6f03_aa5a, "零直存站");
    assert_eq!(ST_CA_UNIT_PTR_SET, 0x6f03_aa64, "非零写站");
    // thunk 逐站（标签域读/解析/setter call）
    assert_eq!(ST_CA_SLOT12_TAG_READ, 0x6f03_a393, "[esi+0x10] 标签域读站");
    // 槽8 读方链站（记录键读/读 +0x54→call [vt+0x18] 槽6）
    assert_eq!(ST_CA_F8_KEY_READ, 0x6f03_a3b7, "[esi+8] 记录键读站");
    // inc [eax+4] modrm 机械解码：ff /0 ＝ INC r/m32；modrm 0x40＝mod01 reg000(EAX) rm000(EAX)
    // ⇒ inc dword [eax+disp8]，disp8=0x04＝TRefCnt 引用计数域在对象 +0x4
    let inc_bytes = [0xffu8, 0x40, 0x04];
    let modrm = inc_bytes[1];
    assert_eq!((modrm >> 6) & 0b11, 0b01, "mod01（disp8 后随）");
    assert_eq!((modrm >> 3) & 0b111, 0b000, "reg=/0＝INC 扩展操作码");
    assert_eq!(modrm & 0b111, 0b000, "rm=EAX＋disp8=0x04＝引用计数域");
    assert_eq!(inc_bytes[2], 0x04, "disp8＝对象 +0x4（TRefCnt）");
    // 写站 disp8 解码：89 41 54＝mov [ecx+disp8],eax；modrm 0x41＝mod01 reg000 rm001(ECX)、disp8=0x54
    assert_eq!(0x54, CA_FIELD_UNIT_PTR, "disp8＝+0x54 字段");
    // 构造清零：c7 46 54 00000000＝mov dword [esi+0x54],0（modrm 0x46＝mod01 reg0 rm110=ESI）
    assert_eq!(ST_CA_CTOR_ZERO_54, 0x6f03_9d91, "构造清零站");
    assert_eq!(FN_CA_BASE_CTOR, 0x6f03_9d40, "基构造");
    assert_eq!(VT_CRLAGENT_BASE, 0x6f95_2834, "基 CRlAgent vftable");
    // 槽8 读方链站（读 +0x54→call [vt+0x18] 槽6）
    assert_eq!(ST_CA_F8_PTR_READ, 0x6f03_a433, "+0x54 读站");
    assert_eq!(ST_CA_F8_FORWARD_CALL, 0x6f03_a43e, "槽6 转发站");
    assert_eq!(FN_CA_SLOT8_FORWARDER, 0x6f03_a3b0, "读方体（150B）");
    // 同偏移异类隔离（or/and 2＝bit1 旗 setter，另一类族）
    assert_eq!(ST_FLAG54_OR, 0x6f04_6419, "or [ecx+0x54],2");
    assert_eq!(ST_FLAG54_AND, 0x6f04_6421, "and [ecx+0x54],−4(=~2)");
    assert_eq!(ST_FLAG54_OR2_TABLED, 0x6f04_6446, "双表解析式 or");
    assert_eq!(ST_FLAG54_AND2_TABLED, 0x6f04_644e, "双表解析式 and");
    assert_eq!(FN_FLAG54_OR2_DIRECT, 0x6f04_6410, "直式旗 setter 体");
    assert_eq!(FN_FLAG54_OR2_TABLE, 0x6f04_6430, "双表解析式旗 setter 体");
    // and imm32 0xfffffffd＝~2 机械解码（836154fd：imm32 LE fd ff ff ff→截 8 位展示 fd）
    assert_eq!(le_u32("fd") & 0xff, 0xfd, "and imm 低字节＝~2 截形");
    // 摘要定性句
    assert!(
        s.contains("+0x54 是**引用计数对象指针**，不是裸句柄（写前先加引用）"),
        "引用计数定性句"
    );
    assert!(
        s.contains("＝**泛型偏移，不可按 +0x54 统一语义**（本档只裁 CAgentBaseAbs 族）"),
        "跨类勿统一句"
    );
    // 13 键白名单比较树（摘要 §2.4 折行＝两段独立 token 断言）
    assert!(
        s.contains("0x6370266{1,5,6,7,8,9,f}／0x6070{656f,6965,726c}"),
        "13 键白名单句（前段）"
    );
    assert!(
        s.contains("0x6066{636c,6c6b}／0x706a7e65"),
        "13 键白名单句（后段）"
    );
}

// ── E13af 快路后半段变换链（EV7 §3 站序＋rel32 机械对拍＋UNPROVEN 四点） ──

#[test]
fn callback_transform_chain_e13af() {
    let s = load_summary_lf(SUM_T);
    // 快路十站序逐 pin＝摘要 §3.1
    assert_eq!(CB_FASTPATH_STATIONS.len(), 10, "快路十站");
    let pin_names = [
        "time", "g1", "b8", "prov", "xform", "bind", "attach", "add3", "add2", "add1",
    ];
    for (i, row) in CB_FASTPATH_STATIONS.iter().enumerate() {
        let l = line_with(&s, &format!("f3.{}: 0x{:08x} ", pin_names[i], row.station));
        assert!(
            l.contains(&format!("[{}]", row.bytes)),
            "站 f3.{} 0x{:08x}: {}",
            pin_names[i],
            row.station,
            l
        );
    }
    // 站序 role 关键词（十站语义逐条）
    for (i, key) in [
        "时间/朝向基",
        "三全局捏合",
        "slot46 位置提供者",
        "slot7 型签",
        "第一变换体",
        "第二变换体＝矩阵合成",
        "附着点体",
        "软加 z",
        "软加 y",
        "软加 x",
    ]
    .iter()
    .enumerate()
    {
        assert!(
            CB_FASTPATH_STATIONS[i].role.contains(key),
            "站[{i}] 缺「{key}」: {}",
            CB_FASTPATH_STATIONS[i].role
        );
    }
    // rel32 机械解码（期望值独立预推）：xform/bind/attach/软加四 callee
    let xform_rel = le_u32("f3382100");
    assert_eq!(
        CB_FASTPATH_STATIONS[4].station + 5 + xform_rel,
        FN_CB_XFORM1_BODY,
        "xform→0x6f8826f0"
    );
    let bind_rel = le_u32("2407e7ff") as i32;
    assert_eq!(
        (CB_FASTPATH_STATIONS[5].station as i64) + 5 + bind_rel as i64,
        FN_CB_XFORM2_BODY as i64,
        "bind→0x6f4df530"
    );
    let attach_rel = le_u32("b4adffff") as i32;
    assert_eq!(
        (CB_FASTPATH_STATIONS[6].station as i64) + 5 + attach_rel as i64,
        FN_CB_ATTACH_BODY as i64,
        "attach→0x6f669be0"
    );
    let add3_rel = le_u32("933b9eff") as i32;
    assert_eq!(
        (CB_FASTPATH_STATIONS[7].station as i64) + 5 + add3_rel as i64,
        FN_CB_SOFTADD as i64,
        "软加→0x6f0529d0"
    );
    // time 站 rel32：e8 4c ff ff ff → −0xb4；0x6f66edbf+5−0xb4=0x6f66ed10
    let time_rel = le_u32("4cffffff") as i32;
    assert_eq!(
        (CB_FASTPATH_STATIONS[0].station as i64) + 5 + time_rel as i64,
        FN_CB_TIMEBASE_BODY as i64,
        "time→0x6f66ed10（160B）"
    );
    // 时间基四域读站＋xor 符号位翻转（imm32 0x80000000）
    assert_eq!(ST_CB_TQ_230, 0x6f66_ed20, "[ctx+0x230] 读站");
    assert_eq!(ST_CB_TQ_234, 0x6f66_ed26, "[ctx+0x234] 读站");
    assert_eq!(ST_CB_TQ_238, 0x6f66_ed38, "[ctx+0x238] 读站");
    assert_eq!(ST_CB_TQ_23C, 0x6f66_ed43, "[ctx+0x23c] 读站");
    assert_eq!(ST_CB_TQ_XOR_SIGN, 0x6f66_ed2c, "符号位翻转站");
    // 3500000080＝xor eax,imm32；imm32 LE 00 00 00 80＝0x80000000
    let xor_bytes = [0x35u8, 0x00, 0x00, 0x00, 0x80];
    assert_eq!(
        u32::from_le_bytes([xor_bytes[1], xor_bytes[2], xor_bytes[3], xor_bytes[4]]),
        0x8000_0000,
        "xor imm32＝0x80000000（符号位翻转）"
    );
    // 时间基 callee 两件（朝向/帧选择＝业务名沿留登记）
    assert_eq!(FN_CB_TIMEBASE_CALL_A, 0x6f61_be20, "朝向/帧选择 A");
    assert_eq!(FN_CB_TIMEBASE_CALL_B, 0x6f46_f440, "朝向/帧选择 B");
    // 三全局捏合址（E13aq 收窄定谳＝初值 0.0f·全 .text 只读三通道）
    assert_eq!(ADDR_CB_FASTPATH_G1, 0x6fbb_81d4);
    assert_eq!(ADDR_CB_FASTPATH_G2, 0x6fbb_81d8);
    let g1 = line_with(&s, "[0x6fbb81d4] static read = None");
    assert!(g1.contains("未初始化尾部"), "G1 静态 None 句: {g1}");
    let g2 = line_with(&s, "[0x6fbb81d8] static read = None");
    assert!(g2.contains("未初始化尾部"), "G2 静态 None 句: {g2}");
    // 第一变换体分支站（第 3 栈参==0 门→取负→四元数旋转）
    assert_eq!(ST_CB_XF1_BRANCH, 0x6f88_26f9, "cmp [ebp+0xc],0 站");
    assert_eq!(ST_CB_XF1_JNE, 0x6f88_2719, "jne 站");
    let xf_branch = line_with(&s, "f3.xf_branch: 0x6f8826f9 ");
    assert!(xf_branch.contains("[837d0c00]"), "cmp [ebp+0xc],0 字节");
    let xf_neg = line_with(&s, "f3.xf_neg: 0x6f882719 ");
    assert!(xf_neg.contains("[7508]"), "jne 站字节");
    let xf_crt = line_with(&s, "f3.xf_crt: 0x6f88271e ");
    assert!(xf_crt.contains("[e88d16efff]"), "取负 call 字节");
    let crt_rel = le_u32("8d16efff") as i32;
    assert_eq!(
        (ST_CB_XF1_NEG_CALL as i64) + 5 + crt_rel as i64,
        FN_CB_XFORM1_NEGATE as i64,
        "取负→0x6f773db0"
    );
    let xf_q = line_with(&s, "f3.xf_q: 0x6f882732 ");
    assert!(xf_q.contains("[e8191a7dff]"), "四元数旋转 call 字节");
    let quat_rel = le_u32("191a7dff") as i32;
    assert_eq!(
        (ST_CB_XF1_QUAT_CALL as i64) + 5 + quat_rel as i64,
        FN_CB_XFORM1_QUAT as i64,
        "四元数→0x6f054150"
    );
    // 第二变换体（矩阵合成）两站
    let bd_e0 = line_with(&s, "f3.bd_e0: 0x6f4df599 ");
    assert!(bd_e0.contains("[e84232b7ff]"), "列装配 call 字节");
    let bd_rel = le_u32("4232b7ff") as i32;
    assert_eq!(
        (ST_CB_BD_ROW1 as i64) + 5 + bd_rel as i64,
        FN_CB_MATRIX_COL_ASSEMBLE as i64,
        "列装配→0x6f0527e0"
    );
    assert_eq!(ST_CB_BD_ROW2, 0x6f4d_f5c8, "第二变换体第二装配站");
    // 附着点体（速度 slot57／fstp z／世界偏移旗门）
    assert_eq!(ST_CB_AT_B8, 0x6f66_9bf1, "call [ctx vt+0xb8] 站");
    assert_eq!(ST_CB_AT_DEFAULT_CALL, 0x6f66_9bf9, "附着点默认体 call 站");
    assert_eq!(ST_CB_AT_SPEED_READ, 0x6f66_9c33, "[eax+0xe4] 速度域读站");
    assert_eq!(ST_CB_AT_SPEED_CALL, 0x6f66_9c48, "速度 call 站");
    assert_eq!(ST_CB_AT_FLAG_TEST, 0x6f66_9c4d, "test [ecx+0x20],0x1000 站");
    let at_e4 = line_with(&s, "f3.at_e4: 0x6f669c33 ");
    assert!(at_e4.contains("[8b80e4000000]"), "mov eax,[eax+0xe4] 字节");
    assert_eq!(ST_CB_AT_FSTP_Z, 0x6f66_9c4a, "fstp [esi+8] 站");
    let fstp = line_with(&s, "f3.at_fstp: 0x6f669c4a ");
    assert!(fstp.contains("[d95e08]"), "fstp 字节");
    let at_flag = line_with(&s, "f3.at_flag: 0x6f669c4d ");
    assert!(
        at_flag.contains("[f7472000100000]"),
        "test [ecx+0x20],0x1000 字节"
    );
    // 世界偏移常量三元组
    assert_eq!(
        ADDR_CB_WORLD_OFFSET_XYZ,
        (0x6fbe_c4c0, 0x6fbe_c4c4, 0x6fbe_c4c8),
        "世界偏移常量三址"
    );
    // 附着点默认体（40B）
    let ap_call = line_with(&s, "f3.ap_call: 0x6f03b73c ");
    assert!(ap_call.contains("[e84f200000]"), "默认体 call 字节");
    let ap_rel = le_u32("4f200000");
    assert_eq!(
        ST_CB_AP_CALL + 5 + ap_rel,
        0x6f03_d790,
        "默认体→位置提供者链 0x6f03d790"
    );
    assert_eq!(
        FN_CB_ATTACH_DEFAULT_BODY, 0x6f03_b720,
        "附着点默认体＝FN_CB_ENDPOINT_HELPER_B 同体"
    );
    assert_eq!(ST_CB_AP_ZERO, 0x6f03_b728, "默认体清零站");
    // UNPROVEN 四点（产品声明与摘要 §3.7 逐条；①②已由 E13aq/EV8 §9 收窄——摘要句为
    // EV7 历史钉不变，产品声明按收窄后口径断言）
    assert_eq!(CB_FASTPATH_UNPROVEN_NOTES.len(), 4, "UNPROVEN 四点");
    assert!(
        s.contains("[0x6fbb81d4]/[0x6fbb81d8] 静态初值不可读"),
        "UNPROVEN①摘要句（前段，EV7 历史钉）"
    );
    assert!(
        s.contains("运行期装载/零初始化值") && s.contains("静态读零值不可证"),
        "UNPROVEN①摘要句（后段，EV7 历史钉）"
    );
    for (i, key) in [
        "装载初值＝0.0f",
        "只读三通道定谳",
        "运行期取值未证",
        "数值正确性仅静态转录",
    ]
    .iter()
    .enumerate()
    {
        assert!(
            CB_FASTPATH_UNPROVEN_NOTES[i].contains(key),
            "UNPROVEN[{i}] 缺「{key}」（E13aq 收窄后口径）"
        );
    }
    // 产品常量与摘要落点对合（xform/bind/attach 体入口）
    assert_eq!(FN_CB_XFORM1_BODY, 0x6f88_26f0);
    assert_eq!(FN_CB_XFORM2_BODY, 0x6f4d_f530);
    assert_eq!(FN_CB_ATTACH_BODY, 0x6f66_9be0);
    assert_eq!(FN_CB_SOFTADD, 0x6f05_29d0);
}

// ── E13aj 型签 4CC 'u3w+'（EV7 §G 记法勘正；字节/普查双通道机械对拍） ──

#[test]
fn unit_type_signature_4cc_e13aj() {
    let s = load_summary_lf(SUM_T);
    // dword→LE 字节机械解码（期望值独立预推，不取自实现输出）
    assert_eq!(
        TAG_UNIT_TYPE_SIGNATURE.to_le_bytes(),
        TAG_UNIT_TYPE_SIGNATURE_BYTES
    );
    assert_eq!(TAG_UNIT_TYPE_SIGNATURE_BYTES, [0x75, 0x33, 0x77, 0x2b]);
    assert_eq!(
        &TAG_UNIT_TYPE_SIGNATURE_BYTES, b"u3w+",
        "4CC 字节串＝'u3w+'"
    );
    assert_eq!(TAG_UNIT_TYPE_SIGNATURE_BYTES.len(), 4, "4CC 长 4");
    assert_ne!(
        b"u3sw+".len(),
        TAG_UNIT_TYPE_SIGNATURE_BYTES.len(),
        "五字符记法≠4CC"
    );
    assert_ne!(
        b"u3sw+",
        &TAG_UNIT_TYPE_SIGNATURE_BYTES[..],
        "'u3sw+'（多插 s）≠实存字节"
    );
    // 同族 4CC 对照（'lga+'/'aga+'）
    assert_eq!(
        TAG_CLASS_AGENT_BASE.to_le_bytes(),
        TAG_CLASS_AGENT_BASE_BYTES
    );
    assert_eq!(
        TAG_CLASS_AGENT_BASE_ALT.to_le_bytes(),
        TAG_CLASS_AGENT_BASE_ALT_BYTES
    );
    assert_eq!(&TAG_CLASS_AGENT_BASE_BYTES, b"lga+");
    assert_eq!(&TAG_CLASS_AGENT_BASE_ALT_BYTES, b"aga+");
    // 全文件普查（EV7 §7.1）：'u3w+' 恰 3 站／'u3sw+' 0 处
    assert_eq!(
        U3W4_IMM_STATIONS,
        [0x6f66_7471, 0x6f66_adb1, 0x6f67_693d],
        "imm32 三站"
    );
    let census = line_with(&s, "'u3w+': 3 处");
    assert!(census.contains("0x6f667471"), "三站首站: {census}");
    let zero = line_with(&s, "'u3sw+': 0 处");
    assert!(zero.contains("[]"), "'u3sw+' 零处: {zero}");
    assert!(s.contains("'lga+': 881 处"), "同族普查 lga 计数");
    assert!(s.contains("'aga+': 19 处"), "同族普查 aga 计数");
    // getter 体 b8 7533772b c3＝mov eax,imm32; ret（EV7 §7.2 摘要形＋详情档字节形）
    let imm = line_with(&s, "f7.u3w_a: 0x6f667471 ");
    assert!(imm.contains("[7533772b]"), "imm32 字节钉");
    assert!(
        s.contains("= `mov eax,0x2b773375; ret`（4 字节立即数）"),
        "getter 体形摘要句"
    );
    // 定谳句（摘要短形＋详情档长形）
    assert!(
        s.contains("型签常量＝**4 字节 4CC**（'u3w+'），不是 5 字符串"),
        "4CC 定谳句（摘要）"
    );
    assert!(s.contains("记法属**笔误**（多插 s）"), "记法勘正句");
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("体均为 `b8 75 33 77 2b c3`＝`mov eax,0x2b773375; ret`"),
        "详情档 getter 字节形"
    );
    assert!(
        doc.contains("型签常量是 **4 字节 4CC**（'u3w+'，第 3 字符 `w`，无 `s`）"),
        "详情档 §G 定谳句"
    );
    assert!(
        doc.contains("全文件零处 `'u3sw+'` 五字节串"),
        "详情档零 'u3sw+' 句"
    );
}

// ── E13ag 八族主表实测界（EV7 §4 机械对拍；槽数勘正＝42 槽非 52） ──

#[test]
fn family_vt_table_bounds_e13ag() {
    let s = load_summary_lf(SUM_T);
    // 八行基址/槽数/末槽/COL 对合摘要 §4.1（期望值独立抄录自摘要行）
    let expect: [(&str, u32, u32, u32, u32); 8] = [
        ("CEffectChainLightning", 0x6f9c_91c8, 42, 0xa4, 0x6fa9_80b4),
        ("CMissileSpiritLink", 0x6f9e_338c, 42, 0xa4, 0x6faa_04e4),
        ("CMissileDrain", 0x6fa2_0328, 43, 0xa8, 0x6fab_4d50),
        (
            "CMissileForkedLightning",
            0x6fa3_0e58,
            42,
            0xa4,
            0x6fab_a108,
        ),
        (
            "CMissileLightningAttack",
            0x6fa3_c034,
            42,
            0xa4,
            0x6fab_da24,
        ),
        ("CMissileManaBurn", 0x6fa3_f0d0, 42, 0xa4, 0x6fab_e844),
        ("CMissileManaFlare", 0x6fa3_f1b8, 42, 0xa4, 0x6fab_e948),
        ("CRopeBase", 0x6fa5_09ac, 42, 0xa4, 0x6fac_a490),
    ];
    assert_eq!(FAMILY_VT_TABLE_ROWS.len(), 8, "八族表八行");
    for (i, (name, base, slots, last, col)) in expect.iter().enumerate() {
        let row = &FAMILY_VT_TABLE_ROWS[i];
        assert_eq!(row.family, *name, "族[{i}] 名");
        assert_eq!(row.base, *base, "族[{i}] 基址");
        assert_eq!(row.slots, *slots, "族[{i}] 槽数");
        assert_eq!(row.last_off, *last, "族[{i}] 末槽偏移");
        assert_eq!(row.col, *col, "族[{i}] COL");
        // 槽数机械推导＝(末槽偏移÷4)+1（期望值独立预推，不取自实现输出）
        assert_eq!(
            row.last_off / 4 + 1,
            row.slots,
            "族[{i}] 槽数推导 (last/4)+1"
        );
        let l = line_with(
            &s,
            &format!("{}: base=0x{:08x} slots={} last=", name, base, slots),
        );
        assert!(
            l.contains(&format!("COL=0x{:08x}", col)),
            "族[{i}] 摘要行: {l}"
        );
    }
    // 42＝24 共享＋18 差异机械等式；Drain 43＝42+1（+0xa8 真槽）
    assert_eq!(
        FAMILY_VT_SHARED_SLOTS.len() + FAMILY_VT_VARYING_SLOT_OFFSETS.len(),
        42,
        "24+18=42"
    );
    assert_eq!(FAMILY_VT_SHARED_SLOTS.len(), 24, "共享槽 24");
    assert_eq!(FAMILY_VT_VARYING_SLOT_OFFSETS.len(), 18, "差异槽 18");
    // 共享槽谱逐行对合摘要 §4.2（slot 号＝off÷4 推导）
    let shared_expect: [(u32, u32); 24] = [
        (0x00, 0x6f02_18c0),
        (0x08, 0x6f05_6af0),
        (0x10, 0x6f05_62e0),
        (0x14, 0x6f05_6300),
        (0x18, 0x6f03_8eb0),
        (0x20, 0x6f03_85c0),
        (0x24, 0x6f02_1750),
        (0x2c, 0x6f03_8bb0),
        (0x30, 0x6f03_8ba0),
        (0x40, 0x6f02_1bc0),
        (0x50, 0x6f03_9300),
        (0x54, 0x6f03_8da0),
        (0x5c, 0x6f03_85d0),
        (0x60, 0x6f02_1a90),
        (0x64, 0x6f02_19d0),
        (0x68, 0x6f02_1760),
        (0x6c, 0x6f02_1740),
        (0x70, 0x6f02_17e0),
        (0x74, 0x6f02_17c0),
        (0x78, 0x6f6b_6510),
        (0x7c, 0x6f6b_78b0),
        (0x80, 0x6f4a_88c0),
        (0x94, 0x6f4a_f600),
        (0x98, 0x6f6b_2b50),
    ];
    for (i, (off, target)) in shared_expect.iter().enumerate() {
        let row = &FAMILY_VT_SHARED_SLOTS[i];
        assert_eq!(row.off, *off, "共享[{i}] 偏移");
        assert_eq!(row.slot, off / 4, "共享[{i}] slot 号推导");
        assert_eq!(row.target, *target, "共享[{i}] 目标");
    }
    // slot38（+0x98）＝共享前驱体（八表同值）
    assert_eq!(FAMILY_VT_SHARED_SLOTS[23].slot, 38, "末行＝slot38");
    assert_eq!(FAMILY_VT_SLOT38_SHARED_PRED, 0x6f6b_2b50, "slot38 共享前驱");
    let slot38 = line_with(&s, "f4.slot38_cecl: 0x6f9c9260 ");
    assert!(slot38.contains("[502b6b6f]"), "slot38 LE dword＝0x6f6b2b50");
    // 差异槽 18 偏移对合摘要 §4.4（含 0x9c/0xa0/0xa4＝安装/NULL/撤消壳域）
    let varying_expect: [u32; 18] = [
        0x04, 0x0c, 0x1c, 0x28, 0x34, 0x38, 0x3c, 0x44, 0x48, 0x4c, 0x58, 0x84, 0x88, 0x8c, 0x90,
        0x9c, 0xa0, 0xa4,
    ];
    assert_eq!(
        FAMILY_VT_VARYING_SLOT_OFFSETS, varying_expect,
        "差异槽偏移谱"
    );
    let varying = line_with(&s, "差异槽 18 个：");
    assert!(varying.contains("'0xa4'"), "差异槽含末槽: {varying}");
    // Drain 43rd 槽真目标（+0xa8；摘要 §4.1 形＝「为真槽」／详情档 §D 形含记录填充调用）
    assert_eq!(CM_DRAIN_EXTRA_SLOT_TARGET, 0x6f5b_6340, "Drain 43rd 槽");
    assert!(
        s.contains("CMissileDrain **43 槽**（+0xa8 为真槽 0x6f5b6340）"),
        "Drain 43 槽摘要句"
    );
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("CMissileDrain 43 槽**（+0xa8＝真槽 0x6f5b6340，体内含 0x6f0434f0／0x6f043700 记录填充调用）"),
        "Drain 43 槽详情档句"
    );
    // 表尾首 dword 八行对合摘要 §4.5（value 钉＋形态 kind）
    let tail_expect: [(&str, u32, &str); 8] = [
        ("CEffectChainLightning", 0x6fa9_8220, "COL头"),
        ("CMissileSpiritLink", 0x6faa_0650, "COL头"),
        ("CMissileDrain", 0x6fab_4ebc, "COL头"),
        ("CMissileForkedLightning", 0x6962_4143, "ASCII串数据"),
        ("CMissileLightningAttack", 0x6962_4143, "ASCII串数据"),
        ("CMissileManaBurn", 0x6962_4143, "ASCII串数据"),
        ("CMissileManaFlare", 0x6fab_eb24, "COL头"),
        ("CRopeBase", 0x706f_5243, "其他"),
    ];
    assert_eq!(FAMILY_VT_TAIL_FIRST_DWORD.len(), 8, "表尾八行");
    for (i, (name, value, kind)) in tail_expect.iter().enumerate() {
        let row = &FAMILY_VT_TAIL_FIRST_DWORD[i];
        assert_eq!(row.family, *name, "表尾[{i}] 名");
        assert_eq!(row.value, *value, "表尾[{i}] 首 dword");
        assert!(row.kind.contains(kind), "表尾[{i}] 形态: {}", row.kind);
        // addr＝基址+表尾偏移机械推导（42 槽族 +0xa8／Drain +0xac）
        let row_vt = &FAMILY_VT_TABLE_ROWS[i];
        let tail_off = if row_vt.slots == 43 { 0xac } else { 0xa8 };
        assert_eq!(row.addr, row_vt.base + tail_off, "表尾[{i}] addr 推导");
    }
    // ASCII 首 dword 换字（期望值独立预推）：0x69624143→LE [43 41 62 69]="CAbi"
    let ascii_bytes = 0x6962_4143u32.to_le_bytes();
    assert_eq!(&ascii_bytes, b"CAbi", "ASCII 串头='CAbi…'");
    let rope_bytes = 0x706f_5243u32.to_le_bytes();
    assert_eq!(&rope_bytes, b"CRop", "CRopeBase 表尾='CRop…'");
    // 52 槽勘正句（详情档 §D；摘要 §4.1 无此句＝以详情档为准）
    assert!(
        s.contains("⇒ 八族主表实测**42 槽**（+0x00..+0xA4）"),
        "42 槽实测界句"
    );
    assert!(
        s.contains(
            "表尾紧随的 dword 因族而异：辅表 COL 头／ASCII 字符串数据（CAbility…）／或多出的一槽"
        ),
        "表尾异质句"
    );
    // 52 槽真相归 E-0250 归属窗（详情档 §D/§H1 句）
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("E-0250「52 槽族口径」对本族**不成立**（52 槽属 CMissileBounce 0x6f9ebe4c，E-0250 行469 已勘正）"),
        "52 槽勘正句"
    );
    assert!(
        doc.contains("E-0250 行715「52 槽」口径已被本窗实测推翻，52 槽真相归 E-0250 归属窗裁决"),
        "详情档 52 槽裁决句"
    );
}

// ── E13ah GL vt slot3 归属勘正（EV7 §5 机械对拍；slot3/slot13 相隔 10 槽） ──

#[test]
fn gl_slot3_body_attribution_e13ah() {
    let s = load_summary_lf(SUM_T);
    // dword 引用站机械推导（期望值独立预推）：0x6f95d96c−GL vt 基＝0x0c＝slot3
    assert_eq!(ADDR_GL_VT_SLOT3_ENTRY, 0x6f95_d96c, "slot3 引用站");
    assert_eq!(ADDR_GL_SLOT13_ENTRY, 0x6f95_d994, "slot13 引用站");
    assert_eq!(
        ADDR_GL_VT_SLOT3_ENTRY - VT_CGXDEVICE_OPENGL,
        0x0c,
        "slot3 偏移推导"
    );
    assert_eq!(
        ADDR_GL_SLOT13_ENTRY - VT_CGXDEVICE_OPENGL,
        0x34,
        "slot13 偏移推导"
    );
    assert_eq!(0x0c / 4, 3, "slot 序号推导＝3");
    assert_eq!(0x34 / 4, 13, "slot 序号推导＝13");
    assert_eq!(13 - 3, 10, "slot3↔slot13 相隔 10 槽");
    // slot3 体＝0x6f0e74e0／slot13 体＝0x6f0e7440（非相邻体；GL vt 前 16 槽实测行）
    assert_eq!(GL_VT_SLOT3_TARGET, 0x6f0e_74e0, "slot3 目标体");
    assert_eq!(
        GL_SLOT13_BODY_BEGIN, 0x6f0e_7440,
        "slot13 目标体（既有常量对合）"
    );
    assert_eq!(GL_SLOT13_BODY_LEN, 154, "slot13 154B（EV6 定谳复核）");
    let vt16 = line_with(
        &s,
        "GL vtable 0x6f95d960：slot3=+0x0c=0x6f0e74e0；slot13=+0x34=0x6f0e7440",
    );
    assert!(!vt16.is_empty(), "GL vt 前 16 槽实测行");
    // 引用普查行（唯一 dword 引用两站）
    let refs = line_with(&s, "dword 引用（目标, 段, 引用站）：");
    assert!(
        refs.contains("'0x6f0e7440', '.rdata', '0x6f95d994'"),
        "slot13 引用行: {refs}"
    );
    assert!(
        refs.contains("'0x6f0e74e0', '.rdata', '0x6f95d96c'"),
        "slot3 引用行: {refs}"
    );
    assert!(s.contains("**两者互不相邻**"), "非相邻句");
    // 体界端点差机械推导（E13ar/EV8 §10.4 记法裁定勘正＝273B：EV7「377B」探针手写
    // 销案＋「端点差 272B」含端 range.end 误当开区间差 1，同 slot13「157B」先例）
    assert_eq!(GL_SLOT3_BODY_BEGIN, 0x6f0e_74e0);
    assert_eq!(GL_SLOT3_BODY_END, 0x6f0e_75f1);
    assert_eq!(
        GL_SLOT3_BODY_END - GL_SLOT3_BODY_BEGIN,
        0x111,
        "端点差 0x111（273B＝E13ar 勘正落码）"
    );
    assert_eq!(GL_SLOT3_BODY_LEN, 273, "GL slot3 体长常量＝273B");
    // 逐站 pin＝摘要 §5.3
    for (pin, bytes) in [
        ("f5.next_prolog: 0x6f0e74e0 ", "[558bec53]"),
        ("f5.next_base3: 0x6f0e74f7 ", "[e814daffff]"),
        ("f5.next_flag: 0x6f0e7501 ", "[c7056c54bc6f01000000]"),
        ("f5.next_win: 0x6f0e750d ", "[e8fe070000]"),
        ("f5.next_hwnd: 0x6f0e7512 ", "[898778050000]"),
        ("f5.next_test: 0x6f0e7518 ", "[85c0]"),
        ("f5.next_ret: 0x6f0e75d5 ", "[c21400]"),
        ("f5.next_fall: 0x6f0e75ee ", "[c21400]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    // rel32 机械解码：基表 slot3 call e8 14 da ff ff → −0x25ec；0x6f0e74f7+5−0x25ec=0x6f0e4f10
    let base3_rel = le_u32("14daffff") as i32;
    assert_eq!(
        (ST_GL_SLOT3_BASE_CALL as i64) + 5 + base3_rel as i64,
        FN_BASE_VT_SLOT3_BODY as i64,
        "基表 slot3→0x6f0e4f10"
    );
    // 主窗创建 call e8 fe 07 00 00 → +0x7fe；0x6f0e750d+5+0x7fe=0x6f0e7d10（E-0011）
    let win_rel = le_u32("fe070000");
    assert_eq!(
        ST_MAIN_WINDOW_CREATE_CALL + 5 + win_rel,
        0x6f0e_7d10,
        "主窗创建→0x6f0e7d10"
    );
    // c7 05 6c54bc6f 01000000：址/值双解码（0x6fbc546c＝脏旗址，值 1）
    assert_eq!(ADDR_MAIN_WINDOW_FLAG, 0x6fbc_546c, "脏旗址");
    let flag_bytes = [0x6cu8, 0x54, 0xbc, 0x6f];
    assert_eq!(
        u32::from_le_bytes(flag_bytes),
        ADDR_MAIN_WINDOW_FLAG,
        "c7 05 imm32 址解码"
    );
    // mov [edi+0x578],eax：modrm 0x87＝mod10 reg000(EAX) rm111(EDI)＋disp32 0x578
    let hwnd_bytes = [0x89u8, 0x87, 0x78, 0x05, 0x00, 0x00];
    let modrm = hwnd_bytes[1];
    assert_eq!((modrm >> 6) & 0b11, 0b10, "mod10（disp32 后随）");
    assert_eq!((modrm >> 3) & 0b111, 0b000, "reg=EAX（源）");
    assert_eq!(modrm & 0b111, 0b111, "rm=EDI（目标基）");
    assert_eq!(
        u32::from_le_bytes([hwnd_bytes[2], hwnd_bytes[3], hwnd_bytes[4], hwnd_bytes[5]]),
        DEVICE_FIELD_HWND_GL,
        "disp32＝0x578＝hWnd 域"
    );
    // HWND 写站锚不受影响仍有效（slot3 体内）
    assert_eq!(ST_DEVICE_HWND_WRITE, 0x6f0e_7512);
    assert!(
        ST_DEVICE_HWND_WRITE >= GL_SLOT3_BODY_BEGIN && ST_DEVICE_HWND_WRITE < GL_SLOT3_BODY_END,
        "HWND 写站∈slot3 体界"
    );
    // D3d 对偶（slot3=0x6f0ebf70；同构写站 0x6f0ebfc8）
    assert_eq!(FN_D3D_VT_SLOT3_BODY, 0x6f0e_bf70, "D3d slot3 体");
    assert_eq!(ST_D3D_SLOT3_HWND_WRITE, 0x6f0e_bfc8, "D3d 同构写站");
    let d3d = line_with(&s, "f5.d3d_hwnd: 0x6f0ebfc8 ");
    assert!(
        d3d.contains("[898378050000]"),
        "D3d 写站字节（mov [ebx+0x578],eax）"
    );
    // 失败路（call [vt+0x10]＝slot4→返 0）
    assert_eq!(ST_GL_SLOT3_FAILPATH_RET, 0x6f0e_75ee, "失败路 ret 站");
    assert!(
        s.contains("失败路（0x6f0e75d8）：call [vt+0x10]（slot4）"),
        "失败路句"
    );
    // 详情档裁定句（EV6 记法勘正）
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("**只对了「是主窗创建体」**，漏了「它是 GL 设备 vtable slot3 的槽体」这一层"),
        "详情档裁定句"
    );
    assert!(
        doc.contains("二者分属 vt+0x0c 与 vt+0x34 两个槽"),
        "详情档分槽句"
    );
    assert!(
        doc.contains("HWND 写站 0x6f0e7512 锚不受影响，仍有效"),
        "详情档锚不受影响句"
    );
}

// ── E13ai slot5 尾段长度记法定谳（EV7 §6 机械对拍；407B 端点式） ──

#[test]
fn strip_tail_length_correction_e13ai() {
    let s = load_summary_lf(SUM_T);
    // 端点差机械推导（期望值独立预推）：0xaf3f−0xada8=0x197=407
    assert_eq!(STRIP_TAIL_END - STRIP_TAIL_BEGIN, 0x197, "端点差 0x197");
    assert_eq!(STRIP_TAIL_LEN_BYTES, 407, "尾段 407B");
    assert_eq!(STRIP_TAIL_INSN_COUNT, 90, "90 条指令");
    assert!(
        s.contains("窗 [0x6f87ada8,0x6f87af3f)：90 条指令，逐条累加 407B = 端点差 407B"),
        "覆盖句"
    );
    assert!(
        s.contains("（无 int3 填充、无空洞：末条 0x6f87af3c `8b7760` 3B 恰止于 0x6f87af3f）"),
        "零填充零空洞句"
    );
    // 245 反证（EV7 §6.2）：两落点均指令中段
    assert!(
        s.contains("EV6 §E 记法「245B」≠ 端点差 407B（0x197）"),
        "245 反证句"
    );
    assert!(
        s.contains("均落在指令中段（非站界）⇒ 245 不是窗内子段长度，也不是任一端的对齐落点"),
        "245 落点句"
    );
    assert!(s.contains("校正口径：**以端点为界**"), "校正口径句");
    // 245 反证机械：0x6f87ada8+245=0x6f87ae9d／0x6f87af3f−245=0x6f87ae4a——
    // 两值均非 ±支顶点写站（0x6f87aeaa/aeba/af04/af13）亦非任何已知站界
    assert_eq!(STRIP_TAIL_BEGIN + 245, 0x6f87_ae9d, "ADA8+245 落点");
    assert_eq!(STRIP_TAIL_END - 245, 0x6f87_ae4a, "AF3F−245 落点");
    for st in [
        ST_TAIL_PLUS_MOVQ,
        ST_TAIL_PLUS_MOV,
        ST_TAIL_MINUS_MOVQ,
        ST_TAIL_MINUS_MOV,
    ] {
        assert_ne!(STRIP_TAIL_BEGIN + 245, st, "245 落点≠顶点写站");
        assert_ne!(STRIP_TAIL_END - 245, st, "245 落点≠顶点写站");
    }
    // 逐站 pin＝摘要 §6.1
    for (pin, bytes) in [
        ("f6.first: 0x6f87ada8 ", "[0f59c3]"),
        ("f6.last: 0x6f87af3c ", "[8b7760]"),
        ("f6.exit_after: 0x6f87af3f ", "[684c17bf6f]"),
        ("f6.loopback: 0x6f87af2f ", "[0f825ffdffff]"),
        ("f6.cursor: 0x6f87aed2 ", "[8344241018]"),
        ("f6.half: 0x6f87ae08 ", "[f30f1015880d956f]"),
        ("f6.plus1: 0x6f87aeaa ", "[660fd66411f4]"),
        ("f6.plus2: 0x6f87aeba ", "[894411fc]"),
        ("f6.minus1: 0x6f87af04 ", "[660fd61411]"),
        ("f6.minus2: 0x6f87af13 ", "[89441108]"),
    ] {
        let l = line_with(&s, pin);
        assert!(l.contains(bytes), "{pin}: {l}");
    }
    // 末条 3B 恰止于窗尾：0x6f87af3c+3==0x6f87af3f
    assert_eq!(ST_TAIL_EXIT_LOAD_60 + 3, STRIP_TAIL_END, "末条 3B 止于窗尾");
    assert_eq!(
        ST_TAIL_EXIT_LOAD_60, 0x6f87_af3c,
        "出口装载站（mov esi,[edi+0x60]）"
    );
    // 循环门 rel32 机械对合（E13ai 站钉＋W6 回边目标复核）
    assert_eq!(ST_TAIL_LOOP_GATE, 0x6f87_af2f, "jb 站");
    let gate_hex = "0f825ffdffff";
    // opcode `0f 82` 占 4 hex 字符，rel32 自索引 4 起＝5ffdffff→0xfffffd5f＝−0x2a1
    let rel = le_u32(&gate_hex[4..]) as i32;
    assert_eq!(rel, -0x2a1, "rel32 解码");
    assert_eq!(
        (ST_TAIL_LOOP_GATE as u64) + 6,
        0x6f87_af35_u64,
        "下一站＝jb 站+6"
    );
    assert_eq!(
        ((ST_TAIL_LOOP_GATE as i64) + 6 + rel as i64) as u32,
        ST_TAIL_LOOP_BACK_TARGET,
        "回边目标 0x6f87ac94"
    );
    // ±支四站产品钉（与 TAIL_STATION_ROLES 表行对指）
    assert_eq!(ST_TAIL_PLUS_MOVQ, 0x6f87_aeaa);
    assert_eq!(ST_TAIL_PLUS_MOV, 0x6f87_aeba);
    assert_eq!(ST_TAIL_MINUS_MOVQ, 0x6f87_af04);
    assert_eq!(ST_TAIL_MINUS_MOV, 0x6f87_af13);
    // ×0.5f 常量装载站：f3 0f 10 15 88 0d 95 6f＝movss xmm2,[disp32]；disp32 LE=0x6f950d88
    assert_eq!(ST_TAIL_HALF_CONST_LOAD, 0x6f87_ae08, "×0.5f 装载站");
    let half_bytes = [0x88u8, 0x0d, 0x95, 0x6f];
    assert_eq!(
        u32::from_le_bytes(half_bytes),
        ADDR_F32_0_5,
        "disp32＝0x6f950d88＝0.5f 常量址"
    );
    // 游标 imm8：83 44 24 10 18＝add [esp+0x10],0x18（24B＝2×12B 顶点）
    let cur_bytes = [0x83u8, 0x44, 0x24, 0x10, 0x18];
    assert_eq!(cur_bytes[4], 0x18, "imm8＝0x18");
    assert_eq!(cur_bytes[4], TAIL_CURSOR_STRIDE as u8, "imm8＝游标步长常量");
    assert_eq!(TAIL_CURSOR_STRIDE, 2 * 12, "游标步长＝2×12B 顶点");
    // 出口装载 push imm32：68 4c17bf6f＝&slot3（下一段首站，不计入本段）
    assert_eq!(le_u32("4c17bf6f"), SLOT3_ADDR, "push imm32＝&slot3");
    // 三段结构（EV7 §6.3 四段 token）
    for seg in [
        "① 0x6f87ada8..0x6f87addc：首行 +=法线×w（三轴 addss 写 [eax]/[+4]/[+8]）",
        "② 0x6f87ade0..0x6f87ae5c：第二行 −=法线×w×0.5（写 [eax+ecx+0xc/0x10/0x14]）",
        "③ 0x6f87ae61..0x6f87af28：±支双 12B 顶点写（movq+mov 各两站）＋游标 +0x18 ＋折叠点拷贝",
        "④ 0x6f87af2b..0x6f87af3c:循环门 jb 0x6f87ac94 ＋出口装载 edx=[edi+0x54]／esi=[edi+0x60]",
    ] {
        assert!(s.contains(seg), "三段结构缺「{seg}」");
    }
    // 详情档 §F 定谳句（245 不成立的端点反证）
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("0xADA8+245＝0x6f87ae9d 与 0xAF3F−245＝0x6f87ae4a **均落在指令中段**"),
        "详情档 245 反证句"
    );
    assert!(doc.contains("**校正＝以端点为界，407B**"), "详情档校正句");
}

// ════════════════════════════════════════════════════════════════════════
// EV8 消费节（SPLAT-STRIP-W9，2026-12-11，世界渲染 w44 第 73 轮＝E13ak–E13ar）
// 权威面＝docs/evidence/e0313.md 增补（SPLAT-STRIP-EV8）§A–§J；验收向量＝
// evidence/summaries/e0313u-splatstrip-ev8-static.txt（255/255，双跑同哈希）。
// 钉值机械引用摘要/详情档原文；消费窗零 REA job。
// ════════════════════════════════════════════════════════════════════════

// ── EV8 §0 摘要身份与检查计数 ──

#[test]
fn ev8_summary_identity_and_pass_counts() {
    let u = load_summary_lf(SUM_U);
    assert_eq!(
        summary_sha256_lf(SUM_U),
        "61baba953a3bb5f7ce184c0eeecc6137553cc1c6b9ead97cc958f7a7280952e8",
        "e0313u 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    assert!(u.contains("PASS 255/255"), "e0313u 检查计数");
    // EV8 摘要身份为「sha256 行＋expected 对照行」双行式（同 EV6/EV7 同构）
    let u_id = line_with(&u, "Game.dll sha256 = e04d");
    assert_eq!(
        u_id.trim(),
        "Game.dll sha256 = e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a",
        "e0313u 目标身份 sha256 行: {u_id}"
    );
    let u_exp = line_with(&u, "expected        = e04d");
    assert!(u_exp.ends_with("OK"), "e0313u expected 对照行: {u_exp}");
    // §1 对账定谳锚＝EV7 七节已清账＋「377B」三处＝本窗 §10 裁定对象
    assert!(
        u.contains("EV7 摘要内「377B」字面量出现 3 处"),
        "§1 377B 裁定对象句"
    );
}

// ── E13ak 表界完整解读（§2：COL 锚定／IG 表／表尾真身／WSIM 槽号换算） ──

#[test]
fn ev8_e13ak_family_table_bounds_and_tail_truth() {
    let u = load_summary_lf(SUM_U);
    // 八族逐行：主表/COL/槽数行在档；产品行 base/slots/last_off/col 全等
    let exp = [
        (
            "CEffectChainLightning",
            0x6f9c_91c8u32,
            42u32,
            0xa4u32,
            0x6fa9_80b4u32,
        ),
        ("CMissileSpiritLink", 0x6f9e_338c, 42, 0xa4, 0x6faa_04e4),
        ("CMissileDrain", 0x6fa2_0328, 43, 0xa8, 0x6fab_4d50),
        (
            "CMissileForkedLightning",
            0x6fa3_0e58,
            42,
            0xa4,
            0x6fab_a108,
        ),
        (
            "CMissileLightningAttack",
            0x6fa3_c034,
            42,
            0xa4,
            0x6fab_da24,
        ),
        ("CMissileManaBurn", 0x6fa3_f0d0, 42, 0xa4, 0x6fab_e844),
        ("CMissileManaFlare", 0x6fa3_f1b8, 42, 0xa4, 0x6fab_e948),
        ("CRopeBase", 0x6fa5_09ac, 42, 0xa4, 0x6fac_a490),
    ];
    assert_eq!(FAMILY_VT_TABLE_ROWS.len(), 8);
    for (i, (fam, base, slots, last_off, col)) in exp.iter().enumerate() {
        let row = &FAMILY_VT_TABLE_ROWS[i];
        assert_eq!(row.family, *fam, "family 行 {i}");
        assert_eq!(
            (row.base, row.slots, row.last_off, row.col),
            (*base, *slots, *last_off, *col),
            "{fam} 行四钉"
        );
        // 槽数机械推导＝(末槽偏移÷4)+1
        assert_eq!((row.last_off / 4) + 1, row.slots, "{fam} 槽数推导");
        let l = line_with(
            &u,
            &format!("{fam}: COL={col:#x} 主表={base:#x} 槽数={slots}"),
        );
        assert!(l.contains("（+0x00"), "{fam} §2.2 行: {l}");
        // E13ak IG 表句：表头 IG 表＝主表基址−0x10，逐族断言（机械推导）
        let ig = base - 0x10;
        let igl = line_with(&u, &format!("表头 IG 表 {ig:#x}〔"));
        assert!(
            igl.contains(&format!("InstanceGenerator@V{fam}")),
            "{fam} 表头 IG 表行: {igl}"
        );
        // E13ak 表尾真身：尾 dword 读址＝base+slots×4（42→+0xa8／Drain 43→+0xac）
        let tail = FAMILY_VT_TAIL_FIRST_DWORD
            .iter()
            .find(|t| t.family == *fam)
            .unwrap_or_else(|| panic!("tail 行缺 {fam}"));
        assert_eq!(tail.addr, base + slots * 4, "{fam} 表尾读址推导");
    }
    // 表尾真身句（§2.3）：不是辅表，是 .rdata 相邻排布＝字符串块→邻类 IG 表→邻类主表
    assert!(
        u.contains("⇒ 表尾不是「辅表」，是 .rdata 的相邻排布：〔可选 C 字符串字面量块〕→〔下一类的 InstanceGenerator 三槽表〕"),
        "表尾真身句"
    );
    assert!(
        u.contains("其中 \"C<族名>\" 串正是该族 slot22 类型名 getter 的返回字面量（§5.5）"),
        "串块↔slot22 对合句"
    );
    // WSIM 槽号 −4 换算句（八行机械核对）
    let wsim = line_with(&u, "跨档槽号换算注记");
    assert!(
        wsim.contains("e0231-wsimsub-ev-static 普查行以 InstanceGenerator 三槽表基址记 vft"),
        "WSIM 换算句前段: {wsim}"
    );
    assert!(
        u.contains("实读落在本档主表 +0x34/+0x38/+0x3c＝slot13/14/15（槽号偏 +4）"),
        "WSIM 换算句后段"
    );
    // ManaBurn 表尾 IG 表与 ManaFlare 表头 IG 表同址互证（§8.1：实 15 张）
    let mb_tail_ig = line_with(&u, "表尾IG CMissileManaFlare");
    let mf_head_ig = line_with(&u, "表头 IG 表 0x6fa3f1a8〔");
    assert!(
        mb_tail_ig.contains("0x6fa3f1a8") && mf_head_ig.contains("0x6fa3f1a8"),
        "同址互证 ManaBurn尾={mb_tail_ig} / ManaFlare头={mf_head_ig}"
    );
}

// ── E13al CRope 基表 41 槽＋覆写矩阵分解 129=122+7（§3） ──

#[test]
fn ev8_e13al_rope_base_and_matrix_decomposition() {
    let u = load_summary_lf(SUM_U);
    // 基表句
    let base_l = line_with(
        &u,
        "CRope vftable 0x6f9b618c（COL 0x6fa92608）＝.?AVCRope@@，41 槽（+0x00..+0xa0）",
    );
    assert!(base_l.contains(".?AVCRope@@"), "CRope 基表行: {base_l}");
    assert!(
        u.contains("⇒ 八族各 42 槽＝CRope 41 槽＋新增 slot41（+0xa4）；CMissileDrain 另多 slot42（+0xa8）。"),
        "基表推导句"
    );
    // 覆写矩阵分解句：129＝122 族覆写体＋7 CRope 基值体；多族共用覆写体组 0；族格 123
    let decomp = line_with(&u, "多族共用同一覆写体的组 0 个");
    assert!(
        decomp.contains("＝122 个族覆写体（每体恰属一族）"),
        "分解句前段: {decomp}"
    );
    assert!(
        u.contains("＋7 个 CRope 基值体；连同 Drain 新增 s42，八族覆写/新增族格共 123"),
        "分解句后段（123 族格）"
    );
    assert!(
        u.contains("⇒ 差异槽内「继承 CRope 基值」的族格 22 个"),
        "继承族格 22 句"
    );
    // 24 共享槽全部＝CRope 基值（纯继承）＝共享体地址 24 个
    assert_eq!(FAMILY_VT_SHARED_SLOTS.len(), 24, "共享槽 24");
    assert_eq!(FAMILY_VT_VARYING_SLOT_OFFSETS.len(), 18, "差异槽 18");
    assert!(
        u.contains("⇒ 全八族同值的槽 24 个（EV7「24 共享槽」），其中 = CRope 基值者 24 槽；共享体地址 24 个"),
        "共享槽全基值句"
    );
    // 逐族继承/覆写计数行（8 行）＋算术和＝槽数闭包
    let counts = [
        ("CEffectChainLightning", 25, 17, 42),
        ("CMissileSpiritLink", 31, 11, 42),
        ("CMissileDrain", 25, 18, 43),
        ("CMissileForkedLightning", 30, 12, 42),
        ("CMissileLightningAttack", 26, 16, 42),
        ("CMissileManaBurn", 26, 16, 42),
        ("CMissileManaFlare", 26, 16, 42),
        ("CRopeBase", 25, 17, 42),
    ];
    for (fam, inh, ovr, slots) in counts {
        let l = line_with(
            &u,
            &format!("{fam}: 继承 CRope 基值 {inh} 槽／覆写或新增 {ovr} 槽"),
        );
        assert!(!l.is_empty(), "{fam} 计数行");
        assert_eq!(inh + ovr, slots, "{fam} 继承+覆写＝槽数闭包");
    }
    // 7 个 CRope 基值体落点抽查（s10 SpiritLink/ForkedLightning 同址继承；s35 七族；s36 六族）
    let s10 = line_with(&u, "s10 +0x28 基值=0x6f49ee90");
    assert!(
        s10.contains("CRope基值:SpiritLink/ForkedLightning"),
        "s10 继承对: {s10}"
    );
    let s35 = line_with(&u, "s35 +0x8c 基值=0x6f4bf080");
    assert!(s35.contains("CRope基值:SpiritLink/Drain/ForkedLightning/LightningAttack/ManaBurn/ManaFlare/CRopeBase"), "s35 七族继承: {s35}");
    let s36 = line_with(&u, "s36 +0x90 基值=0x6f4af620");
    assert!(
        s36.contains("CRope基值:E·ChainLightning/SpiritLink/ForkedLightning/LightningAttack/ManaBurn/ManaFlare；0x6f5bc700:Drain；0x6f6b3630:CRopeBase"),
        "s36 六族继承: {s36}"
    );
}

// ── E13am 42 槽语义总表常量面＋s7 4CC 表＋s34/s36 句（§4–§5；登记面不接线） ──

#[test]
fn ev8_e13am_s7_type_id_and_constants() {
    let u = load_summary_lf(SUM_U);
    let doc = load_summary_lf(DOC_E0313);
    // s7 类型 ID 表：产品 9 行↔摘要 §5.1 逐行（body/imm 双钉）
    assert_eq!(FAMILY_S7_TYPE_ID.len(), 9, "s7 表 9 行（八族＋CRope 基类）");
    for row in &FAMILY_S7_TYPE_ID {
        let l = line_with(&u, &format!("{:#x} imm={:#x}", row.body, row.imm));
        assert!(
            l.contains("LE「"),
            "s7 行 {} body={:#x}: {l}",
            row.family,
            row.body
        );
    }
    // 4CC 钉值抽查：ChainLightning 'lcOX'（LE）／CRope 基类 'oR-B'
    let cl = line_with(&u, "0x6f4bc010 imm=0x584f636c");
    assert!(
        cl.contains("LE「lcOX」 BE「XOcl」"),
        "ChainLightning 4CC: {cl}"
    );
    let rope = line_with(&u, "0x6f6b4bc0 imm=0x422d526f");
    assert!(
        rope.contains("LE「oR-B」 BE「B-Ro」"),
        "CRope 基类 4CC: {rope}"
    );
    assert!(
        u.contains("参照：CAgent s7 返 0x2b616761（'aga+'，E-0178 §H2）；CUnit s7 返 'u3w+'（EV7 §G）——同槽同为类型 ID。"),
        "参照句（同槽同类）"
    );
    // s34 记录索引字段偏移句：六族 +0x78／Drain +0xb4／ManaFlare +0xa0；基值恒 −1
    let drain = line_with(&u, "CMissileDrain              0x6f5ab300 字段=[this+0xb4]");
    assert!(!drain.is_empty(), "Drain s34 行");
    let mf = line_with(&u, "CMissileManaFlare          0x6f6073a0 字段=[this+0xa0]");
    assert!(!mf.is_empty(), "ManaFlare s34 行");
    let six = line_with(&u, "CEffectChainLightning      0x6f49f060 字段=[this+0x78]");
    assert!(!six.is_empty(), "+0x78 六族行");
    let neg = line_with(
        &u,
        "CRope（基类）                0x6f49f070 `or eax,-1; ret`（恒返 −1）",
    );
    assert!(!neg.is_empty(), "CRope 基值恒 −1 行");
    assert!(
        doc.contains("**s34 记录索引字段 getter 偏移因族而异**：六族 +0x78、**Drain +0xb4、ManaFlare +0xa0**"),
        "详情档 s34 勘正句"
    );
    // s36 周期覆写句：0.1f 六族／Drain 0.0f／CRopeBase bit1 二选一
    assert!(
        u.contains("DAT_6fb593bc（.data 原始数据内）＝0x3dcccccd＝0.10000000149011612f；DAT_6fbb81d4＝0.0f（§9）"),
        "s36 常量源句"
    );
    let s36d = line_with(
        &u,
        "CMissileDrain              0x6f5bc700 18B 常量源=['0x6fbb81d4']",
    );
    assert!(!s36d.is_empty(), "Drain s36 0.0f 行");
    let s36b = line_with(&u, "CRopeBase                  0x6f6b3630 39B 常量源=['0x6fb593bc', '0x6fbb81d4']（[this+0x20] bit1 选 0.1f，否则 0.0f）");
    assert!(!s36b.is_empty(), "CRopeBase s36 bit1 二选一行");
    // s35 期望值与 s37 步长机械形
    assert!(
        u.contains("期望值 FUN_6f4b8930＝`mov eax,0x414f636c; ret` LE「lcOA」 BE「AOcl」"),
        "s35 期望值 0x414f636c"
    );
    assert!(
        u.contains("⇒ s35≠0 ? 0xc(12) : 0x19(25)"),
        "s37 步长 12/25 机械形"
    );
    // s10 数值 getter N 谱（EV8 §I.4 历史钉；业务名负结论定谳＝EV9 §B）
    let s10n = line_with(&u, "CMissileManaFlare          0x6f607320 N=15（覆写）");
    assert!(!s10n.is_empty(), "s10 ManaFlare N=15 行");
    assert!(
        u.contains("CMissileSpiritLink         0x6f49ee90 N=10（继承 CRope）"),
        "s10 继承行"
    );
}

// ── E13as–E13av 三业务名定谳＋SLK 负结论消费（EV9 §A–§F；注记级对齐零行为面） ──

#[test]
fn ev9_e13as_e13av_business_names() {
    let v = load_summary_lf(SUM_V);
    let doc = load_summary_lf(DOC_E0313);
    // 摘要身份：LF 归一 sha256＝登记双跑同哈希；检查计数；目标基线身份行
    assert_eq!(
        summary_sha256_lf(SUM_V),
        "60c8c09a1ce5fb2901a2ed83cfe6a18261f4aafcc1e09a0a6d7a4f3edc6dd00b",
        "e0313v 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    // 本摘要无「PASS n/n」总行（EV9 记法）＝逐条 [PASS] 计数 37 且零 [FAIL]
    assert_eq!(v.matches("[PASS]").count(), 37, "e0313v 检查计数 37 条");
    assert!(!v.contains("[FAIL]"), "e0313v 零失败条目");
    assert!(
        v.contains("[PASS] G0.1 Game.dll 基线哈希 e04d1716…0c3a")
            && v.contains("[PASS] G0.2 War3.exe 基线哈希 487622df…5e0f2"),
        "e0313v 目标基线身份行"
    );
    // E13as：s35 归属定谳链逐锚（§G1–G3）
    assert!(
        v.contains("[PASS] G1.1 imm 站恰 3（0x6f4b8930／0x6f4bbaf0／0x6f4ca68c）"),
        "s35 imm 三站"
    );
    assert!(
        v.contains("[PASS] G1.4 COL=0x6fa97f98 TD=0x6fb93a48")
            && v.contains("[PASS] G1.5 TD 名＝.?AVCAbilityChainLightning@@"),
        "s35 COL/TD 双钉"
    );
    assert!(
        v.contains("[PASS] G1.6 槽偏＝+0x1c（slot7，与 s35 体虚调槽对合）")
            && v.contains("[PASS] G1.7 0x6f4bbaf0 .rdata dword 引用恰 1（0x6f9c8d90）"),
        "s35 slot7 偏移与唯一表引用"
    );
    assert!(
        v.contains(
            "[PASS] G2.1 ret 站＝0x6f4bf075（体尾指令字节 0x36=54B，EV8『57B』记法差＝含端/填充记法差异候选归 EV8 归属窗）"
        ),
        "s35 体尾 54B 实测行"
    );
    assert!(
        v.contains("[PASS] G3.1 直接调用恰 11 站  实得 11")
            && v.contains("[PASS] G3.3 B 组（s35 站）cmp esi,eax 真比较唯一"),
        "s35 期望值函数 11 站与 B 组唯一比较"
    );
    // E13as：详情档 s35 业务名句＋s37 步长分支语义句
    assert!(
        doc.contains("### A. ①s35 期望值定谳＝CAbilityChainLightning 类型 ID")
            && doc.contains("**s35 业务名＝「关联对象型签校验谓词」**"),
        "详情档 s35 节与业务名句"
    );
    assert!(
        doc.contains("「关联对象非 CAbilityChainLightning 型时步长 12，否则 25」"),
        "详情档 s37 步长分支语义句"
    );
    // E13at：s10 负结论（§G4–G5）＋详情档负结论句与值域谱
    assert!(
        v.contains(
            "[PASS] G4.1 六族覆写体＋CRope 基值体形＝push [ebp+8]; call 基; add eax,N; ret 4，N 谱 {14,14,11,14,15,11,10}"
        ) && v.contains(
            "[PASS] G4.5 CAgent 基体体形＝33 C0 C2 04 00（xor eax,eax; ret 4，恒 0，E-0178 槽10 空体对合）"
        ),
        "s10 族谱形与 CAgent 基体恒 0"
    );
    assert!(
        v.contains("[PASS] G5.1 站总数＝47  实得 47")
            && v.contains("已知体集合）内 [reg+0x28] 站＝0  命中 []")
            && v.contains("[PASS] G5.4 八枚 s10 体零 E8/E9 外部直接调用  实得 []"),
        "s10 读方普查三通道全负"
    );
    assert!(
        v.contains("[PASS] G5.3 slot9 转发壳 0x6f0384d0 结构站（0x6f0384d8 call [eax+0x28]→xor eax,eax 丢返回值）"),
        "s10 slot9 转发壳丢返回值站"
    );
    assert!(
        doc.contains("**s10 业务名静态不可证＝负结论定谳**")
            && doc.contains("值域谱 {0（CAgent 基）,10（CRope 基）,11,14,15}"),
        "详情档 s10 负结论句与值域谱"
    );
    // E13au：s36 周期常量与注册/分派闭环（§G6–G7）＋详情档业务名句
    assert!(
        v.contains(
            "[PASS] G6.1 DAT_6fb593bc 原始值＝0x3dcccccd（0.10000000149011612f）  0x3dcccccd"
        ) && v.contains("[PASS] G6.2 写形六类指令普查＝0 站（编译期常量定谳，SLK 非载体）")
            && v.contains("[PASS] G6.3 读形站＝17  实得 17"),
        "s36 周期常量写形 0 站定谳"
    );
    assert!(
        v.contains(
            "[PASS] G7.1 全 .text 恰 2 站＝s30 基启动注册站（0x6f6b6611∈FUN_6f6b6510）＋基分派站（0x6f6b7839∈FUN_6f6b7830）  实得 ['0x6f6b6611', '0x6f6b7839']"
        ) && v.contains("G7.2 s30 尾段协议锚（call [vt+0x90](&param_1) 出参→comiss 对 0.0f→lea ecx,[esi+0x64] CAgentTimer 子对象 this→call FUN_6f043700）"),
        "s30 注册/分派闭环与协议锚"
    );
    assert!(
        doc.contains("**s36 业务名＝「0xd01a3 周期事件间隔供给体」**"),
        "详情档 s36 业务名句"
    );
    // E13av：SLK 语料对照负结论（§G8）＋详情档互证句＋契约表四行
    assert!(
        v.contains("[PASS] G8.2 列数与关键词零命中（Units\\UnitBalance.slk）")
            && v.contains("[PASS] G8.2 列数与关键词零命中（Units\\UpgradeData.slk）"),
        "SLK 两表关键词列零命中"
    );
    assert!(
        v.contains("[PASS] G8.3 全库 SLK（listfile 面）列名关键词零命中  实得 []")
            && v.contains("[PASS] G8.4 'lcOA'/'msAA' 单元格值零命中（类型 ID 非语料面）  实得 []"),
        "SLK 全库列名与 4CC 单元格零命中"
    );
    assert!(
        doc.contains("**编译期常量、SLK 语料非载体**——与 C 节写形 0 站互证闭合"),
        "详情档 SLK 互证句"
    );
    for row in [
        "| **E13as** | s35 期望值定谳 |",
        "| **E13at** | s10 负结论＋值域谱 |",
        "| **E13au** | s36 周期语义 |",
        "| **E13av** | SLK 对照负结论 |",
    ] {
        assert!(doc.contains(row), "契约表行: {row}");
    }
    // 产品缺席面正名后余额（E13as–E13av 消费；旧余额句销案由 absent_faces_declared 承载）
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("s10 业务名静态不可证＝EV9 §B 负结论定谳")),
        "ABSENT_FACES s10 负结论句"
    );
    // s35 A 组旧沿留句已由 EV10 消费销案（E13aw 正名＝TRef 型签门 edx 实参定谳；
    // 正名句与 §H3 登记句在位断言归 ev10_e13aw_e13ay_verdicts）
    assert!(
        ABSENT_FACES
            .iter()
            .all(|f| !f.contains("s35 A 组 5 站 esi/edi 语义弱证比较消费面沿留")),
        "ABSENT_FACES s35 A 组旧沿留句已销案"
    );
}

// ── E13aw–E13ay 定谳面消费（SPLAT-STRIP-EV10 §A/§C/§E；注记级对齐零行为改动） ──

#[test]
fn ev10_e13aw_e13ay_verdicts() {
    let v = load_summary_lf(SUM_W);
    let doc = load_summary_lf(DOC_E0313);
    // 摘要身份：LF 归一 sha256＝登记双跑同哈希；检查计数 31 且零 [FAIL]
    assert_eq!(
        summary_sha256_lf(SUM_W),
        "4842a96094df29e847d33e1e34e6a4ac4e5c4d209804cf6a4a88ff049863713f",
        "e0313w 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    assert_eq!(v.matches("[PASS]").count(), 31, "e0313w 检查计数 31 条");
    assert!(!v.contains("[FAIL]"), "e0313w 零失败条目");
    assert!(
        v.contains("[PASS] G0.1 Game.dll 基线哈希") && v.contains("[PASS] G0.2 War3.exe 基线哈希"),
        "e0313w 目标基线身份行"
    );
    // E13aw：五站同构窗（edi 形站 0x6f421540／esi 形站 0x6f4c6e72）＋门比较零读站句
    assert!(
        v.contains(
            "[PASS] G1 0x6f4c6e10@0x6f4c6e72 同构窗 call 6f4b8930→mov esi,eax→slot7→mov edx,esi; mov ecx,eax→call 6f02fbf0"
        ) && v.contains("窗内 esi 的 cmp/test 类读站＝0（门比较零＝消费站唯一为 edx 实参装载）"),
        "s35 A 组五站同构窗形（0x6f4c6e72 站）"
    );
    assert!(
        v.contains(
            "[PASS] G1 0x6f4214d0@0x6f421540 同构窗 call 6f4b8930→mov edi,eax→slot7→mov edx,edi; mov ecx,eax→call 6f02fbf0"
        ),
        "五站 edi 形站（0x6f421540）"
    );
    // E13aw：五宿主归属（COL 锚 slot271 双表＋唯一 caller＋三助手静态全通道零引用）
    assert!(
        v.contains("[PASS] G2.1 0x6f4c6e10＝CAbilityChainLightning 虚表 slot271")
            && v.contains("[PASS] G2.2 0x6f4c6e10＝CAbilityHealingWave 虚表 slot271（两表同槽同体＝基类共享）"),
        "0x6f4c6e10 两表 slot271 共享体定谳"
    );
    assert!(
        v.contains(
            "[PASS] G2.3 0x6f4214d0 唯一 caller＝FUN_6f454eb0；C 组两宿主唯一 caller＝0x6f4692b0 初始化带"
        ),
        "宿主 caller 普查定谳"
    );
    assert!(
        v.contains(
            "[PASS] G2.4 三助手 0x6f435a90/6f44b210/6f459cf0 静态全通道零引用（E8/E9/imm/rdata＝0；Ghidra callers=[]）"
        ),
        "三助手静态全通道零引用"
    );
    // ②'whOA' 类身份定谳（能力域窗归属；本套件只钉 render 侧登记面对合锚）
    assert!(
        v.contains(
            "[PASS] G3.4 'whOA' 类身份定谳＝CAbilityHealingWave（getter 0x6f5c9260＝其虚表 slot7）"
        ),
        "'whOA' 类身份定谳行"
    );
    // E13ay：s10 两步派发通道负结论补强（15 站候选零 CRope 域）＋GL/D3d 设备容器归属
    assert!(
        v.contains(
            "[PASS] G4.1 候选恰 15 站且站址集钉死（规则＝扫至首个 call/jmp/ret，目的寄存器重定义即死）"
        ) && v.contains(
            "[PASS] G4.4 零站∈CRope 八族域（容器全在 GL/D3d 设备域与 0x6f7c/7d timer-event 邻域；0x6f49..0x6f6c 零命中）"
        ),
        "s10 两步派发通道负结论补强"
    );
    assert!(
        v.contains(
            "[PASS] G4.3 GL/D3d 容器＝CGxDeviceOpenGl/CGxDeviceD3d 虚表 slot0（0x6f95d960/0x6f95d87c＝EV4 在档设备表）"
        ),
        "GL/D3d 设备 slot0 容器归属"
    );
    // E13ay：EV8 §H3 抽核定谳（operand-hit 对合＋105 对/631 站＋24 体零写通＋73%）
    assert!(
        v.contains("[PASS] G5.1 Ghidra xrefs 站 operand-hit 复现＝3586/416（EV8 §9 值读+比较基+取址总量对合）"),
        "operand-hit 复现对合"
    );
    assert!(
        v.contains("[PASS] G5.2 直压站→修正参槽（仅 push 计数）配对＝105 对/631 站；窗未解 352 站"),
        "直压站修正参槽配对"
    );
    assert!(
        v.contains(
            "[PASS] G5.4 抽核 24 体目标参写通＝0（23 体零写＋FUN_6f6773f0 param_1＝`*param_1 == DAT_6fbb81d4` 门保护早退体）"
        ) && v.contains("抽核覆盖 462/631 站（73%）；其余＝沿留边界（长尾 callee＋窗未解站）"),
        "抽核 24 体零写通定谳与覆盖"
    );
    // E13ax：s35 体长记法裁定（54B/20 条为准；EV8 原句在档不动）
    assert!(
        v.contains("[PASS] G6.1 s35 实测＝20 条／54B／ret c3 单字节 @0x6f4bf075")
            && v.contains(
                "[PASS] G6.2 EV8 摘要原句「0x6f4bf040   57B  22条」在档（裁定对象真实存在；本窗裁定 54B/20 条为准，EV8 原句不动）"
            ),
        "s35 体长记法裁定双行"
    );
    // 详情档 EV10 节锚：§A 定谳句／§E 裁定句／§C 余量句／归属句／'whOA' 具名
    assert!(
        doc.contains(
            "### A. ① s35 A 组 5 站 esi/edi 消费面定谳（W12 沿留首项清账；EV9 §E.2 销案）"
        ),
        "详情档 EV10 §A 节题"
    );
    assert!(
        doc.contains(
            "**EV9「esi/edi 在伪码未显式消费＝语义弱证站」＝Ghidra 寄存器实参原型未解析伪影；弱证站升格＝期望值实参消费定谳（非死码非未消费）**"
        ),
        "详情档 §A 销案定谳句"
    );
    assert!(
        doc.contains("语义＝**TRef 型签门获取形**"),
        "详情档 §A TRef 型签门句"
    );
    assert!(
        doc.contains(
            "0x6f4c6e10＝**CAbilityChainLightning 虚表 slot271（rdata 0x6f9c91b0）＝CAbilityHealingWave 虚表 slot271（0x6fa33644）**"
        ),
        "详情档 §A 两表 slot271 句"
    );
    assert!(
        doc.contains("域归属＝**CAbility 域**"),
        "详情档 §A 域归属句"
    );
    assert!(
        doc.contains("**'whOA'（0x414f6877）＝类身份定谳：CAbilityHealingWave**"),
        "详情档 §B 'whOA' 具名句"
    );
    assert!(
        doc.contains("**裁定＝54B/20 条为准；EV8 原句不动，以本节为准（勘误体例）**"),
        "详情档 §E 记法裁定句"
    );
    assert!(
        doc.contains(
            "**余量＝长尾 callee＋352 窗未解站沿留（全量闭合归后续取证窗或运行期对拍）；抽核集零写通已定谳**"
        ),
        "详情档 §C 抽核余量句"
    );
    // 产品侧：ABSENT_FACES 正名句（E13aw 消费后余额）＋§H3 登记句；旧句销案由 absent_faces_declared 承载
    assert!(
        ABSENT_FACES.iter().any(|f| f.contains(
            "s35 A 组 5 站消费面已定谳（E13aw＝EV10 §A 消费＝TRef 型签门 FUN_6f02fbf0 edx 实参"
        )),
        "ABSENT_FACES s35 A 组正名句"
    );
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("EV8 §H3 抽核定谳（E13ay＝EV10 §C 消费）")),
        "ABSENT_FACES §H3 抽核定谳登记句"
    );
    assert_eq!(
        ABSENT_FACES.len(),
        7,
        "缺席面余额维持七面（EV10 消费只改写不改面数）"
    );
}

// ── EV11 定谳面消费（§A/§B/§C；注记级对齐零行为改动） ──

#[test]
fn ev11_h3_tail_352_verdicts() {
    let v = load_summary_lf(SUM_X);
    let doc = load_summary_lf(DOC_E0313);
    // 摘要身份：LF 归一 sha256＝登记双跑同哈希；检查计数 20 且零 [FAIL]
    assert_eq!(
        summary_sha256_lf(SUM_X),
        "5034441c63499ce70baeebfe24008153b862ae12fd0a2a61cb21716f24193c0a",
        "e0313x 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    assert_eq!(v.matches("[PASS]").count(), 20, "e0313x 检查计数 20 条");
    assert!(!v.contains("[FAIL]"), "e0313x 零失败条目");
    assert!(
        v.contains("[PASS] G0.1 Game.dll 基线哈希") && v.contains("[PASS] G0.2 War3.exe 基线哈希"),
        "e0313x 目标基线身份行"
    );
    // G1：EV8/EV10 对合复现
    assert!(
        v.contains("[PASS] G1.1 operand-hit 复现＝3586/416（EV8 §9/EV10 G5.1 对合）"),
        "operand-hit 复现行"
    );
    assert!(
        v.contains(
            "[PASS] G1.2 直压站→修正参槽配对复现＝105 对/631 站；窗未解 352 站（EV10 G5.2 复现）"
        ),
        "直压站配对复现行"
    );
    // G2：352 站全量分类闭合（间呼形谱＋jmp 前向/回边）
    assert!(
        v.contains("[PASS] G2.1 352 站全量分类＝间呼 343＋jmp 前向 8＋jmp 回边 1（零窗尽/零反汇编失败/零 jmp 间接）"),
        "352 分类闭合行"
    );
    assert!(
        v.contains(
            "[PASS] G2.2 间呼 343 站全为 call [reg(±disp)] 形（32 形；零 call reg 寄存器直接形）"
        ),
        "间呼形谱行"
    );
    assert!(
        v.contains("('dword ptr [eax]', 124), ('dword ptr [eax + 0x18]', 43), ('dword ptr [eax + 0x124]', 41), ('dword ptr [eax + 0xec]', 40)"),
        "间呼形谱前四形计数行"
    );
    assert!(
        v.contains("[PASS] G2.3 jmp 前向 8 站 6 唯一目标＋回边 1 站（站址钉；回边站 0x6f10cdd4→回跳目标 0x6f10cd83）"),
        "jmp 前向/回边行"
    );
    // G3：尾跳 9 站 resolve 同体对合
    assert!(
        v.contains("[PASS] G3.1 尾跳 9 站容器＝跳转目标容器（jmp 前向＝本体内前向分支站；jmp 回边＝本体内回边站）＝非跨体消费闭合"),
        "尾跳同体闭合行"
    );
    assert!(
        v.contains(
            "站 0x6f10cdd4（jmp-backward）→容器 0x6f10cce0；目标 0x6f10cd83→容器 0x6f10cce0；同体"
        ),
        "回边站同体行"
    );
    // G4：§H3 长尾 37 体零写通＋覆盖 95%＋门族扩员
    assert!(
        v.contains(
            "[PASS] G4.2 长尾 37 体目标参写通＝0（逐体 param_N 写形三 regex〔(?!=) 修正〕零命中）"
        ),
        "长尾 37 体零写通行"
    );
    assert!(
        v.contains("[PASS] G4.4 覆盖推进＝604/631 站（95%）；余量 27 站＝27 个 1 站对沿留"),
        "覆盖 95% 行"
    );
    assert!(
        v.contains("[PASS] G4.5 门比较体两枚正面句在位（0x6f209f40 `*param_6 == DAT_6fbb81d4`／0x6f64bfb0 `*param_1 == DAT_6fbb81d4`→FUN_6f66e050 同 FUN_6f6773f0 门族）"),
        "门族扩员行"
    );
    // G5：CEventTimerEvent 域身份
    assert!(
        v.contains("[PASS] G5.1 五体 0x6f7c7010/6f7d1740/6f7d7780/6f7d7960/6f7d7af0＝CEventTimerEvent 虚表 slot390/5276/5791/5799/5815（COL/TD join 定谳；域归属＝CEventTimerEvent 类）"),
        "五体 slot 域身份行"
    );
    assert!(
        v.contains("[PASS] G5.2 三松散站 rdata 虚表零锚＋0x6f7c7437/0x6f7d4d17 同字节副本（8b 46 28 85 c0 74 08…ff e0 jmp eax 尾跳形）＝Ghidra 函数边界盲区登记"),
        "三松散站盲区登记行"
    );
    // G6：三助手维持
    assert!(
        v.contains("[PASS] G6.2 三助手 0x6f435a90/6f44b210/6f459cf0 rdata 虚表零锚维持（④运行期触达面归能力域窗只登记）"),
        "三助手维持行"
    );
    // 详情档锚：§A/§B/§C 节题＋关键定谳句
    assert!(
        doc.contains("### A. ① §H3 长尾 callee 精化选批＝37 体逐体写通核（EV10 §F.1 长尾清账）"),
        "详情档 §A 节题"
    );
    assert!(
        doc.contains("**写通核＝37 体目标参写通 0**"),
        "详情档 §A 写通核定谳句"
    );
    assert!(
        doc.contains("**记法精化（EV10 G5.4 regex 勘正候选本窗定谳）**")
            && doc.contains("**EV10 24 体结果不受影响**"),
        "详情档 G5.4 勘正定谳双句"
    );
    assert!(
        doc.contains("余量 **27 站＝27 个 1 站对沿留**"),
        "详情档 §A 余量句"
    );
    assert!(
        doc.contains("### B. ② 352 窗未解直压站全量分类闭合（EV10 §F.1 窗未解清账）")
            && doc.contains("**分类谱＝间呼 343＋jmp 前向 8＋jmp 回边 1＝352 全闭合**"),
        "详情档 §B 节题＋分类谱句"
    );
    assert!(
        doc.contains("### C. ③ 0x6f7c–0x7d·0x81 域类身份细裁＝CEventTimerEvent（EV10 §F.6 清账）")
            && doc.contains("**CEventTimerEvent 类虚表成员**"),
        "详情档 §C 节题＋域身份句"
    );
    assert!(
        doc.contains("全量三向定谳＝631 直呼配对"),
        "详情档 §B 三向定谳句"
    );
    // 产品侧：ABSENT_FACES EV11 同步句＋family_vt E13am 块升级；旧句销案由 absent_faces_declared 承载
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("长尾清账（EV11 §A 消费＝§H3 长尾 37 体零写通")),
        "ABSENT_FACES EV11 长尾清账句"
    );
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("写通核覆盖 604/631 站（95%）")),
        "ABSENT_FACES 覆盖 95% 句"
    );
    assert!(
        ABSENT_FACES.iter().any(|f| f.contains(
            "352 窗未解站分类闭合（EV11 §B＝间呼 343 形谱登记＋尾跳 9 站 resolve 同体）"
        )),
        "ABSENT_FACES 352 分类闭合句"
    );
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("CEventTimerEvent 域归属定谳（EV11 §C＝后续消费归事件域窗")),
        "ABSENT_FACES CEventTimerEvent 域句"
    );
    assert_eq!(
        ABSENT_FACES.len(),
        7,
        "缺席面余额维持七面（EV11 消费只改写不改面数）"
    );
}

// ── EV12 定谳面消费（§A/§B/§C；注记级对齐零行为改动） ──

#[test]
fn ev12_h3_full_closure_verdicts() {
    let v = load_summary_lf(SUM_Y);
    let doc = load_summary_lf(DOC_E0313);
    // 摘要身份：LF 归一 sha256＝登记双跑同哈希；检查计数 27 且零 [FAIL]
    assert_eq!(
        summary_sha256_lf(SUM_Y),
        "0734235034dc494318869770f3866502d4c0a6c39c6f807444dbd1e07adfab7a",
        "e0313y 摘要 sha256（LF 归一）＝登记双跑同哈希"
    );
    assert_eq!(v.matches("[PASS]").count(), 27, "e0313y 检查计数 27 条");
    assert!(!v.contains("[FAIL]"), "e0313y 零失败条目");
    assert!(
        v.contains("[PASS] G0.1 Game.dll 基线哈希") && v.contains("[PASS] G0.2 War3.exe 基线哈希"),
        "e0313y 目标基线身份行"
    );
    // G2：§H3 长尾余量＝1 站对 27 推导（JOB24＋≥2 站 callee 双排除）
    assert!(
        v.contains(
            "[PASS] G2.1 singles＝27 个 1 站对（callee∉JOB24 且∉≥2 站集；EV11 G4.4 余量口径）"
        ),
        "singles 推导行"
    );
    // G3：27 体伪码来源（在档复用 7＋本窗 job 20＋resolve 20 站全自容器）
    assert!(
        v.contains("[PASS] G3.4 本窗 job 20 体伪码全在档＋resolve 20 站全自容器"),
        "本窗 job 20 体全在档行"
    );
    // G4：27 对配对槽写通＝0（regex 三形带 (?!=)）
    assert!(
        v.contains("[PASS] G4.1 27 对配对槽写通＝0（regex 三形 \\*param_N= / *(param_N…)= / param_N[…]= 带 (?!=) 逐对零命中）"),
        "27 对写通核零命中行"
    );
    // G5：广义站台实参交叉核（dat_param 全等＋DAT 指针参写通 0＋值传播 reg=eax 形）
    assert!(
        v.contains("[PASS] G5.1 逐站窗口解码＝27 站 callee 对合＋dat_param＝配对槽全等（配对公式站级验证）"),
        "逐站窗口解码行"
    );
    assert!(
        v.contains("[PASS] G5.2 DAT 指针参写通＝0（体内全参扫描；真写通零命中＝§H3 定谳独立通道）"),
        "DAT 指针参写通零行"
    );
    assert!(
        v.contains("[PASS] G5.3 值传播命中全为 reg=eax 形（lea 装载调用方局部缓冲后 push＝出参缓冲，非 &DAT）"),
        "值传播 reg=eax 形行"
    );
    // G6：门族第三枚＝0x6f6053c0 分支门比较读形
    assert!(
        v.contains("[PASS] G6.1 0x6f6053c0 体含 `*param_3 == DAT_6fbb81d4` 分支门（两支 FUN_6f61bc20 / FUN_6f61bc30(0,0,1,1)→FUN_6f46f440）"),
        "门族第三枚行"
    );
    // G7：维持核（三助手＋CEventTimerEvent 域归属现读）
    assert!(
        v.contains("[PASS] G7.1 三助手 0x6f435a90/6f44b210/6f459cf0 rdata 虚表零锚维持（④运行期触达面归能力域窗只登记）"),
        "三助手维持行"
    );
    assert!(
        v.contains("[PASS] G7.4 CEventTimerEvent 域归属句现读在档（EV11 §C 五体 slot390/5276/5791/5799/5815；后续消费归事件域窗）"),
        "CEventTimerEvent 域归属现读行"
    );
    // G8：覆盖推进 631/631（100%）＝§H3 直压站面静态全闭
    assert!(
        v.contains("[PASS] G8.1 覆盖推进＝462（EV10 抽核 24 体）＋142（EV11 长尾 37 体）＋27（本窗 1 站对 27 体）＝631/631 站（100%）＝§H3 直压站面静态全闭"),
        "覆盖 631/631（100%）行"
    );
    // 详情档锚：§A/§B/§C 节题＋关键定谳句
    assert!(
        doc.contains("### A. ① §H3 长尾余量 27 个 1 站对逐体写通核＝0（覆盖推进 631/631＝100%）"),
        "详情档 §A 节题"
    );
    assert!(
        doc.contains("**写通核＝27 对配对槽写通 0**"),
        "详情档 §A 写通核定谳句"
    );
    assert!(
        doc.contains("**覆盖推进＝462（EV10 抽核 24 体）＋142（EV11 长尾 37 体）＋27（本窗 1 站对 27 体）＝631/631 站（100%）＝§H3 直压站面静态全闭**"),
        "详情档 §A 覆盖推进定谳句"
    );
    assert!(
        doc.contains("### B. ② 广义站台实参交叉核＝DAT 指针参零写通（配对槽漂移封死）")
            && doc.contains("**dat_param＝配对槽 27/27 全等**"),
        "详情档 §B 节题＋dat_param 全等句"
    );
    assert!(doc.contains("＝**值传播非常量写回**"), "详情档 §B 值传播句");
    assert!(
        doc.contains("转递面沿留登记：0x6f66a080 param_2 转递 FUN_6f67f7e0"),
        "详情档 §B 转递面句"
    );
    assert!(
        doc.contains("### C. ③ 门族第三枚＝0x6f6053c0 分支门比较读形（EV11 G4.5 门族扩员续）")
            && doc.contains("**0x6f6053c0（param_3，本窗）**"),
        "详情档 §C 节题＋门族累计句"
    );
    // 产品侧：ABSENT_FACES EV12 同步句＋family_vt E13am 块升级；旧句销案由 absent_faces_declared 承载
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("写通核覆盖 631/631 站（100%）＝§H3 直压站面静态全闭")),
        "ABSENT_FACES 静态全闭句"
    );
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("值传播面〔5 体 param_1 出参缓冲收常量值＝0.0f 值拷贝〕")),
        "ABSENT_FACES 值传播面句"
    );
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("转递面〔0x6f66a080 param_2→FUN_6f67f7e0〕")),
        "ABSENT_FACES 转递面句"
    );
    assert!(
        ABSENT_FACES
            .iter()
            .any(|f| f.contains("门族第三枚 0x6f6053c0")),
        "ABSENT_FACES 门族第三枚句"
    );
    assert_eq!(
        ABSENT_FACES.len(),
        7,
        "缺席面余额维持七面（EV12 消费只改写不改面数）"
    );
}

// ── E13an 生命周期闭环（§6：启动→注册→分派→取消→结束） ──

#[test]
fn ev8_e13an_lifecycle_closure() {
    let u = load_summary_lf(SUM_U);
    // 分派 s3：族分派码逐行（3 行抽查）＋基处理形
    assert!(
        u.contains("CEffectChainLightning      0x6f4c6220 79B 码=['0xd01d2', '0xd01d3'] 虚调=['0x5c', '0x84'] 族被调=['0x6f4cb6a0']"),
        "s3 ChainLightning 行"
    );
    assert!(
        u.contains("CMissileDrain              0x6f5d2790 130B 码=['0xd01a4', '0xd01c3', '0xd01d2', '0xd01d3'] 虚调=['0xa8', '0x84', '0x5c'] 族被调=['0x6f5dbf40', '0x6f5d6b10']"),
        "s3 Drain switch 行"
    );
    assert!(
        u.contains("形：`code==0xd01d2 → this->s33()`；`code==0xd01d3 → X() 后 this->s23()`；其余 → CRope 基处理 FUN_6f6b7830"),
        "s3 分派形句"
    );
    assert!(
        u.contains(
            "跳转表 0x6f5d2814（0xd01a4→FUN_6f5dbf40／0xd01c3→s42／0xd01d2→s33／0xd01d3→X＋s23）"
        ),
        "Drain 跳转表四路句"
    );
    // 基启动 s30 全形＋周期事件 0xd01a3
    assert!(
        u.contains("基启动 FUN_6f6b6510 279B：[this+0x20]=0→解析两对象句柄对（FUN_6f037350＋'lga+' 门→obj+0x14/+0x18）"),
        "基启动句前段"
    );
    assert!(
        u.contains("→this->s36(首参)（周期覆写）→`0.0f < 首参` 则 FUN_6f043700(首参,0xd01a3,this,1,0) 注册周期事件 0xd01a3"),
        "基启动句后段（0xd01a3 注册）"
    );
    // 取消 s13：注销计数＝注册数对偶
    assert!(
        u.contains("s13 注销计数＝事件注册数的对偶（SpiritLink／ForkedLightning／LightningAttack 各 1；ChainLightning／CRopeBase／"),
        "注销计数句前段"
    );
    assert!(
        u.contains("ManaBurn 各 2；Drain 3＋FUN_6f044150"),
        "注销计数句后段"
    );
    // 结束 X 全同构句
    assert!(
        u.contains("⇒ X＝结束体：卸装回调（s40）→移除闪电记录（FUN_6f76f000＝取管理器→FUN_6f87a930）→记录索引复位 −1。"),
        "X 结束体句"
    );
    // s42 重订阅体
    assert!(
        u.contains("0x6f5b6340 59B：注销→以 [this+0xd0] 为周期注册 0xd01c3（重订阅体）"),
        "s42 重订阅行"
    );
    // 产品注记块：五句生命周期（E13an 落码面）
    assert_eq!(FAMILY_LIFECYCLE_NOTES.len(), 5, "生命周期五句");
    for key in [
        "启动 s41",
        "基启动 s30＝FUN_6f6b6510 279B",
        "分派 s3",
        "取消 s13",
        "结束 X",
    ] {
        assert!(
            FAMILY_LIFECYCLE_NOTES.iter().any(|n| n.contains(key)),
            "生命周期注记缺「{key}」"
        );
    }
}

// ── E13al（后半）s39/s40 宿主归属＝16 站 edx 源表闭合（§6.3×EV5 §5.2 对合） ──

#[test]
fn ev8_e13al_resolver_host_s39_s40_closure() {
    let u = load_summary_lf(SUM_U);
    // 宿主归属句（§6.3）
    line_with(
        &u,
        "⇒ EV6「回调目标 16 站 edx 源表 {0x6f6b7310×6／NULL×8／0x6f6246f0／0x6f624870}」的宿主＝八族 ×（s39 族回调体，s40 NULL）；",
    );
    assert!(
        u.contains(
            "实参协议 (ecx=记录索引, edx=回调体/NULL, 栈=父 this) 与 EV7 §A 安装体三参协议逐字对合"
        ),
        "安装体三参协议对合句"
    );
    // §6.3 s39 spot 行（族回调体 edx 源）
    assert!(
        u.contains("CMissileLightningAttack    s39 0x6f629a90 22B：`[ecx + 0x78]≠−1 → push this；edx=0x6f6246f0；ecx=记录索引；call FUN_6f76f5a0`"),
        "s39 LightningAttack 专有 edx 行"
    );
    assert!(
        u.contains("CMissileManaFlare          s39 0x6f629ad0 25B：`[ecx + 0xa0]≠−1 → push this；edx=0x6f624870；ecx=记录索引；call FUN_6f76f5a0`"),
        "s39 ManaFlare 专有 edx 行"
    );
    // 产品对合：16 站安装站＝八族 s39（非 NULL 目标 8 行）＋s40（NULL 8 行），
    // s39 站址与 §6.3 host 行 +0x10 机械推导闭
    let s39 = [
        (0x6f4cb_350u32, 0x6f6b_7310u32),
        (0x6f503_c40, 0x6f6b_7310),
        (0x6f5d_6ad3, 0x6f6b_7310),
        (0x6f5d_6af0, 0x6f6b_7310),
        (0x6f629_aa0, 0x6f624_6f0),
        (0x6f629_ac0, 0x6f6b_7310),
        (0x6f629_ae3, 0x6f624_870),
        (0x6f6b_8470, 0x6f6b_7310),
    ];
    let s40 = [
        0x6f4d_288cu32,
        0x6f508_e2c,
        0x6f5d_c22f,
        0x6f5d_c24c,
        0x6f62f_51c,
        0x6f62f_53c,
        0x6f62f_55f,
        0x6f6b_9a5c,
    ];
    let rows = &STRIP_CALLBACK_TARGET_STATIONS;
    assert_eq!(rows.len(), 16, "16 站全表");
    for (st, tgt) in s39 {
        let r = rows
            .iter()
            .find(|r| r.station == st)
            .unwrap_or_else(|| panic!("s39 站 {st:#x} 缺"));
        assert_eq!(r.target, tgt, "s39 站 {st:#x} edx 源");
    }
    for st in s40 {
        let r = rows
            .iter()
            .find(|r| r.station == st)
            .unwrap_or_else(|| panic!("s40 站 {st:#x} 缺"));
        assert_eq!(
            r.target, STRIP_CALLBACK_TARGET_NULL,
            "s40 站 {st:#x} edx=NULL"
        );
    }
    // RESOLVER_HOST_TABLE host 行＝§6.3 s39/s40 体址逐行对合（16 行）
    assert_eq!(RESOLVER_HOST_TABLE.len(), 16, "宿主表 16 行");
    for host_addr in [
        0x6f4cb_340u32,
        0x6f4d_2880,
        0x6f503_c30,
        0x6f508_e20,
        0x6f5d_6ac0,
        0x6f5d_6ae0,
        0x6f5d_c220,
        0x6f5d_c240,
        0x6f629_a90,
        0x6f629_ab0,
        0x6f629_ad0,
        0x6f62f_510,
        0x6f62f_530,
        0x6f62f_550,
        0x6f6b_8460,
        0x6f6b_9a50,
    ] {
        assert!(
            RESOLVER_HOST_TABLE.iter().any(|r| r.host == host_addr),
            "宿主 {host_addr:#x} 在表"
        );
    }
}

// ── E13ao 镜像对与转储（§7：s14/15 布局／s17 组成／s18/19 序列化镜像） ──

#[test]
fn ev8_e13ao_mirror_pairs_and_dump() {
    let u = load_summary_lf(SUM_U);
    // s14/15 spot 行（双子对象／三子对象／专有偏移）
    assert!(
        u.contains("CEffectChainLightning      s14 0x6f4cd610 48B 子对象 ['+0x7c', '+0x90'] vt+0x20 ｜ s15 0x6f4c1430 55B 子对象 ['+0x7c', '+0x90'] vt+0x24 → [this+0x78]=−1"),
        "s14/15 ChainLightning 行"
    );
    assert!(
        u.contains("CMissileDrain              s14 0x6f5d87a0 64B 子对象 ['+0x78', '+0x8c', '+0xa0'] vt+0x20 ｜ s15 0x6f5cede0 74B 子对象 ['+0x78', '+0x8c', '+0xa0'] vt+0x24 → [this+0xb4]=−1"),
        "s14/15 Drain 三子对象行"
    );
    assert!(
        u.contains("CMissileManaBurn           s14 0x6f62b490 54B 子对象 ['+0x84', '+0x98'] vt+0x20 ｜ s15 0x6f622030 61B 子对象 ['+0x84', '+0x98'] vt+0x24 → [this+0x78]=−1"),
        "s14/15 ManaBurn 行"
    );
    // 布局句（步长 0x14）＋s15 末站复位＝与 X 同站语义
    assert!(
        u.contains("⇒ 内嵌子对象布局（s14/15 转发目标，步长 0x14）"),
        "布局句"
    );
    assert!(
        u.contains("s15 末站把 s34 的记录索引字段（§5.3）复位 −1——与 X 结束体同站语义。"),
        "s15 末站复位句"
    );
    // s17 转储组成（IRRIIFFFII 基序＋族插桩抽查）
    assert!(
        u.contains("CRope 基转储 FUN_6f4a3a30 106B：IRRIIFFFII"),
        "s17 基序行"
    );
    assert!(
        u.contains("CMissileManaBurn           s17 0x6f609c50 67B：BRFII"),
        "s17 ManaBurn 行"
    );
    assert!(
        u.contains("CMissileManaFlare          s17 0x6f609ca0 82B：BRIIIF"),
        "s17 ManaFlare 行"
    );
    assert!(
        u.contains("FUN_6f043ff0（RefMini 转储器，本窗 raw f）：FUN_6f1a7bf0(p,\"[RefMini]\")"),
        "RefMini 转储器行"
    );
    // s18/19 序列化镜像：版本门形＋基体继承行＋门字段抽查
    assert!(
        u.contains("版本门形：`DAT_6fbe4374＝{版本 6000, −1, 字段指针}`"),
        "版本门形句"
    );
    assert!(
        u.contains("SpiritLink／ForkedLightning 的 s18/s19＝CRope 基体本身（继承，字段集为 CRope 层 14 域）"),
        "基体继承行"
    );
    let cl18 = line_with(
        &u,
        "无条件字段 ['0xa4', '0xa8', '0xac', '0xb0', '0xb4', '0xb8']／门字段 ['0xbc', '0xc0']",
    );
    assert!(
        cl18.contains("s18 0x6f4cf510 352B"),
        "ChainLightning s18 门字段行: {cl18}"
    );
    let mb18 = line_with(
        &u,
        "门字段 ['0x7c', '0x80']（写 dword 4／写 4B 1／写 float 1）",
    );
    assert!(
        mb18.contains("s18 0x6f62c580 329B"),
        "ManaBurn s18 门字段行: {mb18}"
    );
    // 产品注记块：四句镜像对（E13ao 落码面）
    assert_eq!(FAMILY_MIRROR_NOTES.len(), 4, "镜像对四句");
    for key in [
        "s14 挂接／s15 卸离镜像",
        "s17 调试转储组成",
        "s18 写出／s19 读入存档序列化镜像",
        "版本门形",
    ] {
        assert!(
            FAMILY_MIRROR_NOTES.iter().any(|n| n.contains(key)),
            "镜像注记缺「{key}」"
        );
    }
}

// ── E13ap 对象域（§8：IG 三槽语义／构造链／字段初值表） ──

#[test]
fn ev8_e13ap_object_domain() {
    let u = load_summary_lf(SUM_U);
    // IG 三槽语义句＋15 张同址事实
    assert!(
        u.contains("s0＝创建实例〔取分配器→按 RTTI 名分配（FUN_6f04d150，CDataAllocator::Allocate"),
        "IG s0 语义句"
    );
    assert!(
        u.contains("ManaBurn 表尾 IG 表与 ManaFlare 表头 IG 表同址，实 15 张）"),
        "IG 15 张句"
    );
    // 八族构造链：A 形/B 形 spot 行＋ctor 地址表
    assert!(
        u.contains("CEffectChainLightning      IG.s0 0x6f4b3260 形A：取值体 0x6f4ba550→分配器静态实例 0x6fbe82fc → FUN_6f04d150 分配 → ctor 0x6f48d740；ctor 内调 CRope 构造 FUN_6f48e4f0×1"),
        "A 形 ChainLightning 行"
    );
    assert!(
        u.contains("CMissileSpiritLink         IG.s0 0x6f4f40a0 形B：取值体 0x6f4f8f90→分配器静态实例 0x6fbe8f0c → 创建包装体 0x6f4f6f10"),
        "B 形 SpiritLink 行"
    );
    // 分配器静态实例表 8 址全在档
    for a in [
        0x6fbe82fcu32,
        0x6fbe8f0c,
        0x6fbeab44,
        0x6fbeb3b8,
        0x6fbeb9f0,
        0x6fbebb74,
        0x6fbebb8c,
        0x6fbed2d4,
    ] {
        assert!(
            u.contains(&format!("分配器静态实例 {a:#x}")),
            "分配器实例 {a:#x}"
        );
    }
    // A/B 形机械句（§8.2 形注）
    assert!(
        u.contains("A 形（6 族）＝SEH 框〔取值体→`push −2; push 类 RTTI 名; push 0; lea ecx,[eax+4]; call FUN_6f04d150`"),
        "A 形机械句"
    );
    assert!(
        u.contains("B 形（SpiritLink／ForkedLightning）＝16B 短体〔`push 0; call 取值体; lea ecx,[eax+4]; call 创建包装体`→`ret`〕"),
        "B 形机械句"
    );
    // CRope 构造体 283B 字段初值表 spot 站
    assert!(
        u.contains("CRope 构造体 FUN_6f48e4f0 [0x6f48e4f0,0x6f48e60b) 283B："),
        "CRope ctor 界行"
    );
    assert!(
        u.contains("+0x044 = vftable:.?AVFloatMini@@ (0x6f96fd80)"),
        "FloatMini vftable 站"
    );
    assert!(
        u.contains("+0x048 = mem:floatzero(0x6fbb81d4) (0x6fbb81d4)"),
        "FloatMini 值域初值站（DAT_6fbb81d4＝0.0f）"
    );
    assert!(
        u.contains("+0x064 = vftable:.?AVCAgentTimer@@ (0x6f95254c)"),
        "CAgentTimer 站"
    );
    // 记录索引字段不在构造站内（写方＝s41）
    assert!(
        u.contains(
            "记录索引字段（§5.3）不在任何构造体初始化站内（写方＝启动体 s41，§6.4 已断言）。"
        ),
        "记录索引字段写方句"
    );
    // 产品注记块：四句对象域（E13ap 落码面）
    assert_eq!(FAMILY_OBJECT_DOMAIN_NOTES.len(), 4, "对象域四句");
    for key in [
        "InstanceGenerator<F> 三槽表语义",
        "八族构造链",
        "CRope 构造体 FUN_6f48e4f0 283B",
        "记录索引字段不在任何构造体初始化站内",
    ] {
        assert!(
            FAMILY_OBJECT_DOMAIN_NOTES.iter().any(|n| n.contains(key)),
            "对象域注记缺「{key}」"
        );
    }
}

// ── E13aq 零浮点常量三通道只读定谳（§9；EV7 §H3 收窄） ──

#[test]
fn ev8_e13aq_zero_float_constants_readonly() {
    let u = load_summary_lf(SUM_U);
    // 静态初值可证句（PE 零填充）
    assert!(
        u.contains(".data 虚拟大小 0xa163c > 原始 0x5f000：原始数据覆盖 VA [0x6fb59000, 0x6fbb8000)；两址 0x6fbb81d4／0x6fbb81d8"),
        ".data 尺寸句"
    );
    assert!(
        u.contains("静态初值＝0x00000000（float 0.0f）——静态可证，非运行期未知量。"),
        "初值定谳句"
    );
    // 三通道：Ghidra xrefs 写 0（两址行）＋字节级写型全零＋前向数据流 0
    let g1 = line_with(
        &u,
        "0x6fbb81d4：Ghidra xrefs 3653 站 ⇒ 值读 2063／比较基 562／取址 961／其他 0／**写 0**",
    );
    assert!(g1.contains("间址写 0"), "G1 xrefs 行: {g1}");
    let g2 = line_with(
        &u,
        "0x6fbb81d8：Ghidra xrefs 442 站 ⇒ 值读 144／比较基 27／取址 245／其他 0／**写 0**",
    );
    assert!(g2.contains("间址写 0"), "G2 xrefs 行: {g2}");
    assert!(
        u.contains("⇒ 两址在全 .text 只读：作 `comiss/ucomiss xmm0,[addr]` 比较基、`mov/movss` 值装载、`push offset` 作 float* 实参；"),
        "只读三通道收口句"
    );
    assert!(
        u.contains("用法三类：CRope 构造 FloatMini 初值（+0x48/+0x50/+0x58）、"),
        "用法三类句"
    );
    // 写判定勘正句（capstone5 fstp/movq 误报只读＝详情档 §G 载体）
    let doc = load_summary_lf(DOC_E0313);
    assert!(
        doc.contains("写判定按操作数位置法（capstone 5 对 fstp/movq 目的操作数误报只读——本窗实测勘正，不取访问标志）"),
        "写判定勘正句（详情档 §G）"
    );
    // 产品注记收窄面（E13aq 落码）：①装载初值 0.0f＋②只读三通道定谳
    assert_eq!(CB_FASTPATH_UNPROVEN_NOTES.len(), 4);
    assert!(
        CB_FASTPATH_UNPROVEN_NOTES[0].contains("装载初值＝0.0f")
            && CB_FASTPATH_UNPROVEN_NOTES[0].contains("PE 节语义静态可证"),
        "UNPROVEN① 收窄句"
    );
    assert!(
        CB_FASTPATH_UNPROVEN_NOTES[1].contains("只读三通道定谳")
            && CB_FASTPATH_UNPROVEN_NOTES[1].contains("capstone5"),
        "UNPROVEN② 收窄句"
    );
    assert_eq!(ADDR_CB_FASTPATH_G1, 0x6fbb_81d4);
    assert_eq!(ADDR_CB_FASTPATH_G2, 0x6fbb_81d8);
}

// ── E13ar GL slot3 体 273B 记法裁定（§10.4；本窗唯一产品常量改动） ──

#[test]
fn ev8_e13ar_gl_slot3_body_end_correction() {
    let u = load_summary_lf(SUM_U);
    let doc = load_summary_lf(DOC_E0313);
    // 摘要 §10.4 裁定行（三方一致）
    assert!(
        u.contains("GL vt slot3 体 [0x6f0e74e0,0x6f0e75f1)＝273B（0x111）／68 条指令；"),
        "slot3 体 273B 裁定行"
    );
    assert!(
        u.contains("ret 站 ['0x6f0e75d5:ret 0x14', '0x6f0e75ee:ret 0x14']（末站 3B 止于 0x6f0e75f1），后随 int3×15；Ghidra range [0x6f0e74e0, 0x6f0e75f0]（含端）total_bytes=273。"),
        "ret 站/含端 range 行"
    );
    assert!(
        u.contains("裁定＝273B：①摘要 §5.3「377B」系探针 note() 手写字面量"),
        "377B 销案句"
    );
    assert!(
        u.contains("②EV7 详情档 §E 端点记法「[0x6f0e74e0, 0x6f0e75f0)」及「端点差 0x110＝272B」差 1——把 Ghidra 含端 range.end 当开区间；"),
        "272B 差 1 成因句"
    );
    assert!(
        u.contains("③W7 产品常量 GL_SLOT3_BODY_BEGIN/END 与 W8 审计句沿用 272B ⇒ 勘正候选（归写码窗：END 0x6f0e75f0→0x6f0e75f1，长度 272→273）。"),
        "勘正候选句（W7/W8 沿用 272B）"
    );
    assert!(
        u.contains(
            "参照：D3d slot3 体 0x6f0ebf70 Ghidra total_bytes=122（含端 range.end 0x6f0ebfe9）。"
        ),
        "D3d 参照行"
    );
    assert!(
        u.contains(
            "同源先例：slot13 的「157B」同类（Ghidra 含端 0x6f0e74d9 → 端点 0x6f0e74da＝154B）。"
        ),
        "slot13 同源先例句"
    );
    // 详情档 §H 裁定与 §J 契约行（唯一产品常量改动候选）
    assert!(
        doc.contains("**勘正候选归写码窗（END 0x6f0e75f0→0x6f0e75f1，长度 272→273）**"),
        "详情档 §H 勘正候选句"
    );
    assert!(
        doc.contains("本窗唯一产品常量改动候选"),
        "详情档 §J E13ar 行"
    );
    // 产品落码：END 0x6f0e75f1／LEN 273（E13ar 勘正）
    assert_eq!(GL_SLOT3_BODY_BEGIN, 0x6f0e_74e0);
    assert_eq!(GL_SLOT3_BODY_END, 0x6f0e_75f1);
    assert_eq!(GL_SLOT3_BODY_LEN, 273);
    assert_eq!(
        GL_SLOT3_BODY_END - GL_SLOT3_BODY_BEGIN,
        0x111,
        "273B＝0x111"
    );
    assert_eq!(
        GL_SLOT3_BODY_LEN,
        GL_SLOT3_BODY_END - GL_SLOT3_BODY_BEGIN,
        "LEN＝端点差"
    );
    // 站锚仍在体界内（ret 两站＋HWND 写站）
    assert!(ST_GL_SLOT3_RET < GL_SLOT3_BODY_END, "ret 站∈体界");
    assert!(
        ST_GL_SLOT3_FAILPATH_RET < GL_SLOT3_BODY_END,
        "失败路 ret∈体界"
    );
    assert!(
        ST_DEVICE_HWND_WRITE >= GL_SLOT3_BODY_BEGIN && ST_DEVICE_HWND_WRITE < GL_SLOT3_BODY_END,
        "HWND 写站∈slot3 体界（E13ah 锚不受影响）"
    );
}
