//! E-0092 证据检查：存档写侧编排模型层 × Game.dll 活档字节锚。
//!
//! 刀面归属（仲裁注记/让面记录在 docs/evidence/e0092.md 尾）：SW 让面后
//! 常量段由本窗收编、模型层由本窗产出——本测覆盖：
//! - 写侧编排模型层六面：会话序号推进/回绕闩锁/桶下标纯函数、工作者完成
//!   回调契约（读写双队列/节点字段面〔E-0092 增补结论③错位疑云消解＝三跳
//!   闭环·两类节点字段面并存〕）、写分发门序模型、失败路径
//!   动作模型、块头/载荷中继实参模型、控制分发器六路分支；
//! - 活档字节锚族（零桥直读，锚点均出自 E-0092 登记事实）：构造链
//!   `Ordinal_401(200,"AsyncFile.cpp",0x116)` 推栈序 + 内嵌回收器 (8,8) +
//!   0xC×8 队列/桶表初始化 + 哨兵三元组；ASYNCFILEOP 节点九字段存储指令
//!   序（偏移常量生成锚）；序号域 `inc [+0x54]`/`mov [+0x58],1`/插查双基
//!   disp8；工作者主循环（事件/双队列/句柄门/SetFilePointer/WriteFile
//!   IAT 槽 0x6f94e174/读路同构/双完成 vcall）；写分发七调用链〔键查
//!   `cmp [x+0xC]==ECX`·ECX=键 id〔增补结论①〕〕；失败路径
//!   `+0x100` 键门→前检+拆除 thunk 直调（e9→FUN_6f878ef0）→清门
//!   〔增补结论④勘正：ctx 收闭实走前检内 0x6f878eb0→0x6f879d10 关闭对；
//!   窗内直调拆除 thunk 承活档登记〕；回收标签串；RTTI
//!   三链正名（CSaveGame/NetGameStore/ChunkHeader 回收器 + 由构造体指令
//!   立即数导出的 AsyncFile/ASYNCFILEOP 回收器两链）。
//! - 宽度张力注记（仲裁注记在档）：+0x54 契约记 u16 域（块头序号域），
//!   活档/伪码为 dword 宽度自增（`ff 46 54`）——本测按活档字节直锚张力
//!   双侧，模型按契约 u16 域实现。
//!
//! 语料缺失/失配=红（诚实失败）。

mod common;

use common::sha256;
use std::path::Path;
use war3::pe::{ImportName, PeImage};
use war3::save::{
    asyncfile_control_branch, block_write_fail_action, seq_bucket_index, seq_bucket_insert_off,
    seq_bucket_lookup_off, write_dispatch_outcome, AsyncFileControlBranch, BlockWriteFailAction,
    BlockWriteRelay, DispatchOutcome, FileOffsetCursor, SessionSeqCounter, WorkerQueue,
    ASYNCFILEOP_MIN_SIZE, ASYNCFILEOP_OFF_BUF, ASYNCFILEOP_OFF_EDX_PASSTHROUGH,
    ASYNCFILEOP_OFF_FLAGS, ASYNCFILEOP_OFF_LEN, ASYNCFILEOP_OFF_LINK, ASYNCFILEOP_OFF_OFFSET,
    ASYNCFILEOP_OFF_OP_KIND, ASYNCFILEOP_OFF_SEQ, ASYNCFILEOP_OFF_ZERO, ASYNCFILEOP_TAG_VA,
    ASYNCFILE_CALLBACK_A_VA, ASYNCFILE_CALLBACK_B_VA, ASYNCFILE_CTX_ALLOC_LINE,
    ASYNCFILE_CTX_ALLOC_TAG, ASYNCFILE_CTX_OFF_CRITICAL_SECTION, ASYNCFILE_CTX_SIZE,
    ASYNCFILE_RECYCLER_INIT_ARGS, CHUNKHEADER_RECYCLER_VTABLE_VA, CHUNK_HEADER_LEN,
    CSAVEGAME_VTABLE_VA, CTX_COMPLETED_SENTINEL_NOT_SELF_OFF, CTX_COMPLETED_SENTINEL_SELF_OFF,
    CTX_COMPLETED_SENTINEL_ZERO_OFF, CTX_NODE_OFF_KEY, CTX_NODE_OFF_NOTIFY, DISPATCH_GATE_STAGES,
    ERROR_IO_PENDING, FN_ASYNCFILEOP_ENQUEUE, FN_ASYNCFILE_COMPLETE_POST,
    FN_ASYNCFILE_CTL_DISPATCH, FN_ASYNCFILE_CTX_CTOR, FN_ASYNCFILE_CTX_INIT,
    FN_ASYNCFILE_CTX_REGISTER, FN_ASYNCFILE_CTX_TEARDOWN, FN_ASYNCFILE_RECYCLE_SEQ,
    FN_ASYNCFILE_REFCOUNT_DEC, FN_ASYNCFILE_REFCOUNT_INC, FN_ASYNCFILE_WORKER_LOOP,
    FN_BIT_WRITE_RELAY, FN_BIT_WRITE_SCHED, FN_BLOCK_WRITER, FN_CALLBACK_QUEUE_INIT,
    FN_CTX_ENTER_CS, FN_CTX_LEAVE_CS, FN_LOCK_A_ENTER, FN_LOCK_A_LEAVE, FN_NOTIFY_BIND,
    FN_NOTIFY_CLEAR, FN_RECYCLER_FREE, FN_RECYCLER_SUBCTOR, FN_SESSION_BUFFER_FETCH, FN_SET_EVENT,
    FN_TRANSPORT_SUBMIT, FN_WAIT_SINGLE_OBJECT, FN_WRITE_FAIL_A, FN_WRITE_FAIL_CTX_THUNK,
    FN_WRITE_FAIL_PRE, NETGAMESTORE_VTABLE_VA, SAVE_CONTEXT_CHAIN_VA, SEQ_BUCKET_COUNT,
    SEQ_BUCKET_INSERT_BASE_OFF, SEQ_BUCKET_LOOKUP_BASE_OFF, SEQ_BUCKET_STRIDE,
    SESSION_SEQ_COUNTER_OFF, SESSION_SEQ_WRAP_FLAG_OFF, SETFILEPOINTER_BEGIN, WAIT_INFINITE,
    WORKER_EXIT_HANDLE, WORKER_HOST_OFF_CRITICAL_SECTION, WORKER_HOST_OFF_EVENT,
    WORKER_HOST_OFF_FILE_HANDLE, WORKER_HOST_OFF_READ_QUEUE, WORKER_HOST_OFF_WRITE_QUEUE,
    WORKER_NODE_OFF_BUF, WORKER_NODE_OFF_LEN, WORKER_READ_NODE_OFF_BUF, WORKER_READ_NODE_OFF_LEN,
    WORKER_VT_OFF_STEP, WRITEFILE_IAT_SLOT_BYTES, WRITEFILE_IAT_VA, WRITE_FLAG_HEADER,
    WRITE_FLAG_PAYLOAD, WRITE_SESSION_GATE_OFF,
};

const GAME_DLL: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../testdata/WarcraftIIIFrozenThrone/Game.dll"
);
const GAME_DLL_SHA256: &str = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a";

/// 读档 + 基线断言 + 解析 + 回调（摘要不符=红：地址/取值前提失效）。
fn with_pe(f: impl FnOnce(&PeImage<'_>)) {
    let path = Path::new(GAME_DLL);
    let data = std::fs::read(path).unwrap_or_else(|e| panic!("读不到 {}: {e}", path.display()));
    assert_eq!(
        sha256(&data),
        hex(GAME_DLL_SHA256),
        "Game.dll 摘要不符——证据基线已变，本测试的地址/取值前提失效"
    );
    let pe = PeImage::parse(&data).expect("PE 解析");
    f(&pe);
}

fn hex(s: &str) -> [u8; 32] {
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).unwrap();
    }
    out
}

/// 子串搜索（活档字节锚用）。
fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// u32 → LE 4B。
fn le32(v: u32) -> [u8; 4] {
    v.to_le_bytes()
}

/// 扫窗内 e8 rel32 调用目标集合。
fn call_targets(window: &[u8], window_va: u32) -> Vec<(u32, u32)> {
    let mut out = Vec::new();
    for i in 0..window.len().saturating_sub(4) {
        if window[i] == 0xe8 {
            let rel =
                i32::from_le_bytes([window[i + 1], window[i + 2], window[i + 3], window[i + 4]]);
            let site = window_va + i as u32;
            out.push((site, (site as i64 + 5 + rel as i64) as u32));
        }
    }
    out
}

/// 读函数窗（越界=panic：锚点前提失效）。
fn win<'a>(pe: &PeImage<'a>, va: u32, len: usize) -> &'a [u8] {
    let rva = pe.va_to_rva(va).expect("VA 不在映像内");
    pe.read(rva, len).expect("读函数窗")
}

/// RTTI 链走读：vtable-4 → COL → +0x0C pTypeDescriptor → +0x08 修饰名
/// （x86 COL.pTypeDescriptor=绝对 VA，E-0092 §4 探针口径）。
fn rtti_name(pe: &PeImage<'_>, vtable_va: u32) -> (u32, String) {
    let rva = |va: u32| pe.va_to_rva(va).expect("VA 不在映像内");
    let col = pe.read_u32(rva(vtable_va - 4)).expect("读 COL 指针");
    let td = pe.read_u32(rva(col + 0xC)).expect("读 TypeDescriptor");
    let name = pe.cstr(rva(td + 8), 96).expect("读修饰名");
    (col, name.to_string())
}

// ---------------------------------------------------------------------------
// ① 构造链活档锚：Ordinal_401(200,"AsyncFile.cpp",0x116) + 构造体字段面
// ---------------------------------------------------------------------------

#[test]
fn asyncfile_ctor_chain_live() {
    with_pe(|pe| {
        // 构造 FUN_6f8791d0：推栈序 push 0x116 → push "AsyncFile.cpp" 串址 →
        // push 200 → call Ordinal_401（活档：6a 00 68 16 01 00 00 68 <str>
        // 68 c8 00 00 00 … e8）。
        let ctor = win(pe, FN_ASYNCFILE_CTX_CTOR, 0x140);
        let push_line = [0x68u8]
            .into_iter()
            .chain(le32(ASYNCFILE_CTX_ALLOC_LINE))
            .collect::<Vec<_>>();
        let pos = ctor
            .windows(push_line.len())
            .position(|w| w == push_line.as_slice())
            .expect("构造应含 push 0x116（AsyncFile.cpp:0x116）");
        let str_va = u32::from_le_bytes(ctor[pos + 6..pos + 10].try_into().expect("push 串址"));
        assert_eq!(ctor[pos + 5], 0x68, "0x116 后应紧跟 push 串址");
        assert_eq!(
            pe.cstr(pe.va_to_rva(str_va).unwrap(), 32).unwrap(),
            ASYNCFILE_CTX_ALLOC_TAG,
            "构造分配串应为 \"AsyncFile.cpp\""
        );
        assert!(
            contains(
                ctor,
                &[vec![0x68u8], le32(ASYNCFILE_CTX_SIZE).to_vec()].concat()
            ),
            "构造应含 push 200（对象尺寸）"
        );
        // 调用链（e8 目标，全为登记址）：构造体 → 注册 → 等待原语 → 锁 A 对。
        let targets = call_targets(ctor, FN_ASYNCFILE_CTX_CTOR);
        for expect in [
            FN_ASYNCFILE_CTX_INIT,
            FN_ASYNCFILE_CTX_REGISTER,
            FN_WAIT_SINGLE_OBJECT,
            FN_LOCK_A_ENTER,
            FN_LOCK_A_LEAVE,
        ] {
            assert!(
                targets.iter().any(|&(_, t)| t == expect),
                "构造链应含 call 0x{expect:08x}"
            );
        }

        // 构造体 FUN_6f878760：TInstanceRecycler(8,8) + vtable@+0 +
        // 回收器 vtable@+0x24 + 0xC×8 队列/桶表 + 哨兵三元组。
        let body = win(pe, FN_ASYNCFILE_CTX_INIT, 0xF0);
        assert!(
            contains(
                body,
                &[
                    0x6a,
                    ASYNCFILE_RECYCLER_INIT_ARGS[0] as u8,
                    0x6a,
                    ASYNCFILE_RECYCLER_INIT_ARGS[1] as u8
                ]
            ),
            "构造体应含 push 8; push 8（TInstanceRecycler(8,8)）"
        );
        assert!(
            contains(body, &[0x8d, 0x4f, 0x24]),
            "lea ecx,[edi+0x24] 回收器子件"
        );
        // vtable@+0（mov [edi],imm32）与回收器 vtable@+0x24（mov [edi+0x24],imm32）
        // ——立即数即两虚表 VA，走 RTTI 正名（Ghidra 具名符号的活档互证）。
        let p0 = body
            .windows(2)
            .position(|w| w == [0xc7, 0x07])
            .expect("mov [edi],vftable");
        let vt = u32::from_le_bytes(body[p0 + 2..p0 + 6].try_into().unwrap());
        let (_, name) = rtti_name(pe, vt);
        assert!(
            name.contains("AsyncFile"),
            "ctx+0x00 虚表 RTTI 应为 AsyncFile（实读 {name}）"
        );
        let p24 = body
            .windows(3)
            .position(|w| w == [0xc7, 0x47, 0x24])
            .expect("mov [edi+0x24],recycler-vftable");
        let rvt = u32::from_le_bytes(body[p24 + 3..p24 + 7].try_into().unwrap());
        let (_, rname) = rtti_name(pe, rvt);
        assert!(
            rname.contains("TInstanceRecycler@UASYNCFILEOP"),
            "ctx+0x24 RTTI 应为 TInstanceRecycler<ASYNCFILEOP>（实读 {rname}）"
        );
        // 0xC×8 队列/桶表初始化：push 8（count）; push 0xC（entry）; lea eax,[edi+0x5C]。
        assert!(
            contains(
                body,
                &[
                    0x6a,
                    SEQ_BUCKET_COUNT as u8,
                    0x6a,
                    SEQ_BUCKET_STRIDE as u8,
                    0x8d,
                    0x47,
                    SEQ_BUCKET_INSERT_BASE_OFF as u8
                ]
            ),
            "队列/桶表初始化 (count=8, entry=0xC, base=+0x5C)"
        );
        // 回调对推栈（LAB_6f2f18c0 / FUN_6f2f1b20）。
        assert!(
            contains(
                body,
                &[vec![0x68u8], le32(ASYNCFILE_CALLBACK_B_VA).to_vec()].concat()
            ),
            "构造体应含 push FUN_6f2f1b20 回调"
        );
        assert!(
            contains(
                body,
                &[vec![0x68u8], le32(ASYNCFILE_CALLBACK_A_VA).to_vec()].concat()
            ),
            "构造体应含 push LAB_6f2f18c0 回调"
        );
        // 序号域清零（+0x54 计数器 / +0x58 回绕旗标——事实①×②交叉）。
        assert!(
            contains(
                body,
                &[
                    vec![0xc7, 0x47, SESSION_SEQ_COUNTER_OFF as u8],
                    vec![0, 0, 0, 0]
                ]
                .concat()
            ),
            "构造体应清 +0x54 序号计数器"
        );
        assert!(
            contains(
                body,
                &[
                    vec![0xc7, 0x47, SESSION_SEQ_WRAP_FLAG_OFF as u8],
                    vec![0, 0, 0, 0]
                ]
                .concat()
            ),
            "构造体应清 +0x58 回绕旗标"
        );
        // 完成链表哨兵三元组：lea eax,[edi+0xC0]; 双清零; mov [eax],eax;
        // not eax; mov [edi+0xC4],eax; mov dword [edi+0xBC],0。
        assert!(
            contains(
                body,
                &[
                    vec![0x8d, 0x87],
                    le32(CTX_COMPLETED_SENTINEL_SELF_OFF).to_vec()
                ]
                .concat()
            ),
            "lea eax,[edi+0xC0] 哨兵自指槽"
        );
        assert!(
            contains(body, &[0x89, 0x00, 0xf7, 0xd0]),
            "mov [eax],eax; not eax（自指+取反）"
        );
        assert!(
            contains(
                body,
                &[
                    vec![0x89, 0x87],
                    le32(CTX_COMPLETED_SENTINEL_NOT_SELF_OFF).to_vec()
                ]
                .concat()
            ),
            "mov [edi+0xC4],~self"
        );
        assert!(
            contains(
                body,
                &[
                    vec![0xc7, 0x87],
                    le32(CTX_COMPLETED_SENTINEL_ZERO_OFF).to_vec(),
                    vec![0, 0, 0, 0]
                ]
                .concat()
            ),
            "mov dword [edi+0xBC],0"
        );
        // 调用链：回收器子件构造 + 队列初始化。
        let bt = call_targets(body, FN_ASYNCFILE_CTX_INIT);
        for expect in [FN_RECYCLER_SUBCTOR, FN_CALLBACK_QUEUE_INIT] {
            assert!(
                bt.iter().any(|&(_, t)| t == expect),
                "构造体应含 call 0x{expect:08x}"
            );
        }
    });
}

// ---------------------------------------------------------------------------
// ① ASYNCFILEOP 节点契约：九字段存储指令序（偏移常量生成锚）+ 尺寸门
// ---------------------------------------------------------------------------

#[test]
fn asyncfileop_node_fields_live() {
    with_pe(|pe| {
        let w = win(pe, FN_ASYNCFILEOP_ENQUEUE, 0x140);
        // 尺寸门：cmp [ebp-8],0x30；再分配 push 0x30；回收器虚表 +0xC 分配。
        assert!(
            contains(w, &[0x83, 0x7d, 0xf8, ASYNCFILEOP_MIN_SIZE as u8]),
            "回收器尺寸门 cmp 0x30"
        );
        assert!(
            contains(w, &[0x6a, ASYNCFILEOP_MIN_SIZE as u8]),
            "push 0x30 再分配"
        );
        assert!(
            contains(w, &[0xff, 0x50, 0x0c]),
            "call [回收器虚表+0xC] 分配"
        );
        // 九字段存储：mov [ebx+disp8],eax（disp8 = 登记偏移常量直生成）。
        for off in [
            ASYNCFILEOP_OFF_OP_KIND,
            ASYNCFILEOP_OFF_OFFSET[0],
            ASYNCFILEOP_OFF_OFFSET[1],
            ASYNCFILEOP_OFF_EDX_PASSTHROUGH,
            ASYNCFILEOP_OFF_LEN,
            ASYNCFILEOP_OFF_FLAGS,
            ASYNCFILEOP_OFF_BUF,
        ] {
            assert!(
                contains(w, &[0x89, 0x43, off as u8]),
                "节点字段存储 mov [ebx+0x{off:x}],eax"
            );
        }
        // +0x24 恒 0：mov dword [ebx+0x24],0。
        assert!(
            contains(
                w,
                &[
                    vec![0xc7, 0x43, ASYNCFILEOP_OFF_ZERO as u8],
                    vec![0, 0, 0, 0]
                ]
                .concat()
            ),
            "节点 +0x24 恒 0 存储"
        );
        // 链接对清零（+0x00/+0x04）。
        assert!(
            contains(w, &[0xc7, 0x03, 0x00, 0x00, 0x00, 0x00]),
            "节点 +0x00 清零"
        );
        assert!(
            contains(w, &[0xc7, 0x43, ASYNCFILEOP_OFF_LINK[1] as u8, 0, 0, 0, 0]),
            "节点 +0x04 清零"
        );
        // 调用链：回收器查询（既有 FN_SESSION_BUFFER_FETCH）+ 临界区对。
        let t = call_targets(w, FN_ASYNCFILEOP_ENQUEUE);
        for expect in [FN_SESSION_BUFFER_FETCH, FN_CTX_ENTER_CS, FN_CTX_LEAVE_CS] {
            assert!(
                t.iter().any(|&(_, x)| x == expect),
                "入队原语应含 call 0x{expect:08x}"
            );
        }
    });
}

// ---------------------------------------------------------------------------
// ① 序号域：推进/回绕/桶表双基活档锚 + 回收标签串
// ---------------------------------------------------------------------------

#[test]
fn session_seq_domain_live() {
    with_pe(|pe| {
        let w = win(pe, FN_ASYNCFILEOP_ENQUEUE, 0x140);
        // inc dword [esi+0x54]（dword 宽度张力在档：契约 u16 域/活档 dword 形）。
        assert!(
            contains(w, &[0xff, 0x46, SESSION_SEQ_COUNTER_OFF as u8]),
            "序号计数器自增 inc [esi+0x54]"
        );
        // 回绕置旗标：mov dword [esi+0x58],1；旗标门 cmp dword [esi+0x58],0。
        assert!(
            contains(
                w,
                &[
                    vec![0xc7, 0x46, SESSION_SEQ_WRAP_FLAG_OFF as u8],
                    vec![1, 0, 0, 0]
                ]
                .concat()
            ),
            "回绕置 mov [esi+0x58],1"
        );
        assert!(
            contains(w, &[0x83, 0x7e, SESSION_SEQ_WRAP_FLAG_OFF as u8, 0x00]),
            "旗标门 cmp [esi+0x58],0"
        );
        // 撞号查桶：mov eax,[esi+eax*4+0x64]（查基 disp8 直锚）。
        assert!(
            contains(w, &[0x8b, 0x44, 0x86, SEQ_BUCKET_LOOKUP_BASE_OFF as u8]),
            "查桶基 +0x64（disp8）"
        );
        // 插入桶基：lea eax,[eax+0x17]（×4 = +0x5C）。
        assert!(
            contains(w, &[0x8d, 0x40, 0x17]),
            "插桶基 +0x5C（0x17×4 形）"
        );
        // 走查键比较：cmp [eax+0x8],edi（节点 +0x8 桶键）。
        assert!(
            contains(w, &[0x39, 0x78, ASYNCFILEOP_OFF_SEQ as u8]),
            "撞号走查 cmp [eax+0x8],seq"
        );

        // 回收 FUN_6f878e00：查基同式 + 桶键比较 + 回收调用四推栈
        // （push -2; push 标签; push 0x30; push 节点; lea ecx,[edi+0x24]）。
        let r = win(pe, FN_ASYNCFILE_RECYCLE_SEQ, 0x90);
        assert!(
            contains(r, &[0x83, 0xe0, 0x07, 0x8d, 0x04, 0x40]),
            "序号 &7 → ×3 步进取指"
        );
        assert!(
            contains(r, &[0x39, 0x50, ASYNCFILEOP_OFF_SEQ as u8]),
            "回收走查 cmp [eax+0x8],seq"
        );
        let tag_push = [
            vec![0x6a, 0xfe],
            vec![0x68],
            le32(ASYNCFILEOP_TAG_VA).to_vec(),
            vec![0x6a, ASYNCFILEOP_MIN_SIZE as u8, 0x50, 0x8d, 0x4f, 0x24],
        ]
        .concat();
        assert!(
            contains(r, &tag_push),
            "回收四推栈（-2/标签/0x30/节点/+0x24 子件）"
        );
        let rt = call_targets(r, FN_ASYNCFILE_RECYCLE_SEQ);
        assert!(
            rt.iter().any(|&(_, t)| t == FN_RECYCLER_FREE),
            "回收应调 FUN_6f78a5c0"
        );
        // 回收标签串（Ghidra 符号 s___AUASYNCFILEOP___6fb8a8bc 的活档实串
        // = RTTI 形名 .?AUASYNCFILEOP@@——节点类型三线互证第三线）。
        assert_eq!(
            pe.cstr(pe.va_to_rva(ASYNCFILEOP_TAG_VA).unwrap(), 32)
                .unwrap(),
            ".?AUASYNCFILEOP@@",
            "回收标签串应为 ASYNCFILEOP RTTI 形名"
        );
    });
}

// ---------------------------------------------------------------------------
// ① 序号推进/回绕闩锁/桶下标纯函数模型
// ---------------------------------------------------------------------------

#[test]
fn session_seq_model_pure() {
    let mut c = SessionSeqCounter::new();
    assert_eq!((c.counter(), c.wrap_flag()), (0, false), "构造初值");
    assert_eq!(c.next(), 1, "先自增后取值");
    assert!(!c.requires_wrap_scan(), "未回绕不走查");
    // 推进到 0xFFFF（u16 域上界）——单调 +1 全程闭合。
    for _ in 2..=0xFFFFu16 {
        c.next();
    }
    assert_eq!(c.counter(), 0xFFFF);
    assert!(!c.wrap_flag(), "0xFFFF 未回绕");
    assert_eq!(c.next(), 0, "回绕到 0");
    assert!(c.wrap_flag(), "回绕置 +0x58 旗标");
    assert!(c.requires_wrap_scan(), "闩锁后每次入队都走撞号桶走查");
    assert_eq!(c.next(), 1, "回绕后继续单调");
    assert!(c.wrap_flag(), "旗标闩锁不回落");

    // 桶下标（(seq&7)）：边界与回绕段。
    assert_eq!(seq_bucket_index(0), 0);
    assert_eq!(seq_bucket_index(7), 7);
    assert_eq!(seq_bucket_index(8), 0, "8 桶回卷");
    assert_eq!(seq_bucket_index(9), 1);
    assert_eq!(seq_bucket_index(0xFFFF), 7);
    // 插入/查桶偏移（两基表达式）。
    assert_eq!(seq_bucket_insert_off(0), 0x5C);
    assert_eq!(seq_bucket_insert_off(1), 0x68);
    assert_eq!(seq_bucket_insert_off(7), 0xB0);
    assert_eq!(seq_bucket_insert_off(8), 0x5C);
    assert_eq!(seq_bucket_lookup_off(0), 0x64);
    assert_eq!(seq_bucket_lookup_off(7), 0xB8, "查基 7 桶 = 0x64+7×0xC");
    assert_eq!(
        seq_bucket_lookup_off(7),
        SEQ_BUCKET_LOOKUP_BASE_OFF + 7 * SEQ_BUCKET_STRIDE
    );
    // 两基相差 8（=步长-4），同一下标域一致。
    for s in 0u16..16 {
        assert_eq!(
            seq_bucket_lookup_off(s as u32) - seq_bucket_insert_off(s),
            8,
            "插/查两基恒差 8"
        );
    }
    // 布局闭合：桶表区 [0x5C, 0x5C+8×0xC) 止于完成哨兵 0xBC。
    assert_eq!(
        SEQ_BUCKET_INSERT_BASE_OFF + SEQ_BUCKET_COUNT * SEQ_BUCKET_STRIDE,
        CTX_COMPLETED_SENTINEL_ZERO_OFF,
        "8 桶区右界应贴完成链表哨兵 0xBC"
    );
}

// ---------------------------------------------------------------------------
// ③ 工作者线程主循环契约：活档锚（事件/双队列/句柄门/寻址/WriteFile IAT）
// ---------------------------------------------------------------------------

#[test]
fn worker_loop_live() {
    with_pe(|pe| {
        let w = win(pe, FN_ASYNCFILE_WORKER_LOOP, 0x180);
        // 等待：push -1; push [esi+0x8C]; call [WaitForSingleObject]。
        assert!(
            contains(
                w,
                &[
                    vec![0x6a, 0xff, 0xff, 0xb6],
                    le32(WORKER_HOST_OFF_EVENT).to_vec()
                ]
                .concat()
            ),
            "WaitForSingleObject(事件@+0x8C, INFINITE) 推栈"
        );
        // 双队列取头 + 文件句柄 + 临界区。
        assert!(
            contains(w, &[0x8b, 0x7e, WORKER_HOST_OFF_WRITE_QUEUE as u8]),
            "写队列取头 [esi+0x78]"
        );
        assert!(
            contains(
                w,
                &[vec![0x8b, 0xbe], le32(WORKER_HOST_OFF_READ_QUEUE).to_vec()].concat()
            ),
            "读队列取头 [esi+0x84]"
        );
        assert!(
            contains(w, &[0x8b, 0x5e, WORKER_HOST_OFF_FILE_HANDLE as u8]),
            "文件句柄 [esi+0x6C]"
        );
        assert!(
            contains(w, &[0x8d, 0x5e, WORKER_HOST_OFF_CRITICAL_SECTION as u8]),
            "临界区 [esi+0x44]"
        );
        // 句柄 -1 退出门（写/读两段各一）。
        assert!(
            contains(w, &[0x83, 0xfb, 0xff, 0x74]),
            "句柄==-1 门（cmp ebx,-1; jz）"
        );
        // 寻址：64 位文件偏移低/高双字（高入栈传 &high，低直传）。
        assert!(
            contains(w, &[0x8b, 0x47, 0x14],),
            "高双字 [edi+0x14]（+0x10 同窗在案）"
        );
        assert!(
            contains(w, &[0xff, 0x77, 0x10, 0x53]),
            "低双字 [edi+0x10] 推栈"
        );
        // 写路：push [edi+len]; push [edi+buf]; push 句柄; call [WriteFile IAT]。
        let wf_call = [
            vec![0xff, 0x77, WorkerQueue::Write.node_len_off() as u8],
            vec![
                0xff,
                0x77,
                WorkerQueue::Write.node_buf_off() as u8,
                0x53,
                0xff,
                0x15,
            ],
            le32(WRITEFILE_IAT_VA).to_vec(),
        ]
        .concat();
        assert!(
            contains(w, &wf_call),
            "WriteFile(buf@+0x30, len@+0x28) IAT 调用"
        );
        // 读路同构（len@+0x24/buf@+0x28，ReadFile 槽 0x6f94e21c 本窗直读）。
        let rf_call = [
            vec![0xff, 0x77, WorkerQueue::Read.node_len_off() as u8],
            vec![
                0xff,
                0x77,
                WorkerQueue::Read.node_buf_off() as u8,
                0x53,
                0xff,
                0x15,
            ],
            le32(0x6f94_e21c).to_vec(),
        ]
        .concat();
        assert!(
            contains(w, &rf_call),
            "ReadFile(buf@+0x28, len@+0x24) IAT 调用"
        );
        // 完成 vcall：写 vt+0x1C / 读 vt+0x20 / 步进 vt+0x18。
        assert!(
            contains(
                w,
                &[0xff, 0x52, WorkerQueue::Write.completion_vt_off() as u8]
            ),
            "写完成回调 call [edx+0x1C]"
        );
        assert!(
            contains(
                w,
                &[0xff, 0x52, WorkerQueue::Read.completion_vt_off() as u8]
            ),
            "读完成回调 call [edx+0x20]"
        );
        assert!(
            contains(w, &[0xff, 0x50, WORKER_VT_OFF_STEP as u8]),
            "步进回调 call [eax+0x18]"
        );

        // IAT 槽内容（F6：槽读 00 6f b5 00；LE=RVA 0xb56f00 证实基址）。
        let slot = pe
            .read(pe.va_to_rva(WRITEFILE_IAT_VA).unwrap(), 4)
            .expect("读 WriteFile IAT 槽");
        assert_eq!(slot, WRITEFILE_IAT_SLOT_BYTES, "WriteFile IAT 槽冻结字节");
        // 导入表交叉：KERNEL32.WriteFile 的 IAT 槽 VA 应即登记槽。
        let mut found = false;
        for d in pe.import_directory().expect("导入表") {
            if !d.dll.eq_ignore_ascii_case("KERNEL32.dll") {
                continue;
            }
            for s in &d.symbols {
                if let ImportName::Name(n) = &s.name {
                    if *n == "WriteFile" {
                        assert_eq!(
                            pe.image_base() + s.iat_rva,
                            WRITEFILE_IAT_VA,
                            "KERNEL32.WriteFile IAT 槽 VA"
                        );
                        found = true;
                    }
                }
            }
        }
        assert!(found, "导入表应含 KERNEL32.WriteFile");

        // 模型面：双队列契约闭合（偏移/vcall/节点字段——增补结论③错位疑云
        // 消解·两类节点字段面并存）。
        assert_eq!(WorkerQueue::Write.host_off(), WORKER_HOST_OFF_WRITE_QUEUE);
        assert_eq!(WorkerQueue::Read.host_off(), WORKER_HOST_OFF_READ_QUEUE);
        assert_eq!(WorkerQueue::Write.node_len_off(), WORKER_NODE_OFF_LEN);
        assert_eq!(WorkerQueue::Write.node_buf_off(), WORKER_NODE_OFF_BUF);
        assert_eq!(WorkerQueue::Read.node_len_off(), WORKER_READ_NODE_OFF_LEN);
        assert_eq!(WorkerQueue::Read.node_buf_off(), WORKER_READ_NODE_OFF_BUF);
        // 增补结论③（错位疑云消解·三跳闭环）：工作节点 {len,buf} 与会话
        // ASYNCFILEOP {len@+0x20, buf@+0x2C} 偏移不同＝两类节点字段面并存
        // （OsTcp 节点 vs ASYNCFILEOP），非错位——不对齐断言照留。
        assert_ne!(
            WorkerQueue::Write.node_len_off(),
            war3::save::ASYNCFILEOP_OFF_LEN,
            "增补结论③：工作者 len 偏移 ≠ ASYNCFILEOP len 偏移（两类节点字段面并存）"
        );
        assert_eq!(WORKER_EXIT_HANDLE, 0xFFFF_FFFF);
        assert_eq!(WAIT_INFINITE, 0xFFFF_FFFF);
        assert_eq!(SETFILEPOINTER_BEGIN, 0);
        assert_eq!(ERROR_IO_PENDING, 0x3e5);
    });
}

// ---------------------------------------------------------------------------
// ④ 写分发门序：活档七调用链 + 键/通知门 + 纯模型
// ---------------------------------------------------------------------------

#[test]
fn dispatch_gate_live_and_model() {
    with_pe(|pe| {
        let w = win(pe, FN_BIT_WRITE_SCHED, 0xC0);
        // 链头全局装载 + 键比较 + 通知门（偏移常量生成锚）。
        assert!(
            contains(
                w,
                &[vec![0x8b, 0x35], le32(SAVE_CONTEXT_CHAIN_VA).to_vec()].concat()
            ),
            "mov esi,[DAT_6fbf169c] 链头装载"
        );
        assert!(
            contains(w, &[0x39, 0x7e, CTX_NODE_OFF_KEY as u8]),
            "键比较 cmp [esi+0xC],ECX（键 id·增补结论①）"
        );
        assert!(
            contains(w, &[0x39, 0x5e, CTX_NODE_OFF_NOTIFY as u8]),
            "通知门 cmp [esi+0x10],0"
        );
        // 七调用链（登记门序全落位）。
        let t = call_targets(w, FN_BIT_WRITE_SCHED);
        for expect in [
            FN_LOCK_A_ENTER,
            FN_ASYNCFILEOP_ENQUEUE,
            FN_ASYNCFILE_REFCOUNT_INC,
            FN_TRANSPORT_SUBMIT,
            FN_ASYNCFILE_RECYCLE_SEQ,
            FN_ASYNCFILE_REFCOUNT_DEC,
            FN_LOCK_A_LEAVE,
        ] {
            assert!(
                t.iter().any(|&(_, x)| x == expect),
                "写分发应含 call 0x{expect:08x}"
            );
        }

        // 门序模型（各关口终态）。
        assert_eq!(
            write_dispatch_outcome(true, true, true, true, 7),
            DispatchOutcome::SessionNull,
            "ECX 空→返 0"
        );
        assert_eq!(
            write_dispatch_outcome(false, false, true, true, 7),
            DispatchOutcome::ChainMiss,
            "链查未命中→返 0"
        );
        assert_eq!(
            write_dispatch_outcome(false, true, false, true, 7),
            DispatchOutcome::NotifyUnbound,
            "通知未绑→不入队"
        );
        assert_eq!(
            write_dispatch_outcome(false, true, true, true, 0x1234),
            DispatchOutcome::Submitted { seq: 0x1234 },
            "投递成功→返 seq"
        );
        assert_eq!(
            write_dispatch_outcome(false, true, true, false, 0x1234),
            DispatchOutcome::SubmitFailedRecycled { seq: 0x1234 },
            "投递失败→回收+引用--→返 0"
        );
        // 门序登记表（7 段：末段含失败回收对）。
        assert_eq!(DISPATCH_GATE_STAGES.len(), 7);
        assert!(
            DISPATCH_GATE_STAGES[3].contains("通知已绑"),
            "第 4 关=通知门"
        );
        assert!(DISPATCH_GATE_STAGES[6].contains("失败"), "末段含失败回收支");
    });
}

// ---------------------------------------------------------------------------
// ⑤ 失败路径：+0x100 门 → 拆除 thunk → 清门（活档）+ 动作模型
// ---------------------------------------------------------------------------

#[test]
fn fail_path_live_and_model() {
    with_pe(|pe| {
        let w = win(pe, FN_WRITE_FAIL_A, 0x21);
        assert_eq!(&w[0..3], &[0x56, 0x8b, 0xf1], "push esi; mov esi,ecx 序言");
        let t = call_targets(w, FN_WRITE_FAIL_A);
        assert_eq!(t[0].1, FN_WRITE_FAIL_PRE, "首调应为前检 FUN_6f2f2f10");
        assert_eq!(t[1].1, FN_WRITE_FAIL_CTX_THUNK, "次调应为拆除 thunk");
        // +0x100 门装载与清零（disp32 形）。
        assert!(
            contains(
                w,
                &[vec![0x8b, 0x8e], le32(WRITE_SESSION_GATE_OFF).to_vec()].concat()
            ),
            "mov ecx,[esi+0x100] 会话门装载"
        );
        assert!(
            contains(
                w,
                &[
                    vec![0xc7, 0x86],
                    le32(WRITE_SESSION_GATE_OFF).to_vec(),
                    vec![0, 0, 0, 0]
                ]
                .concat()
            ),
            "mov dword [esi+0x100],0 清门"
        );
        // 拆除 thunk：e9 rel32 → FUN_6f878ef0。
        let thunk = win(pe, FN_WRITE_FAIL_CTX_THUNK, 5);
        assert_eq!(thunk[0], 0xe9, "thunk 应为 jmp rel32");
        let rel = i32::from_le_bytes([thunk[1], thunk[2], thunk[3], thunk[4]]);
        assert_eq!(
            (FN_WRITE_FAIL_CTX_THUNK as i64 + 5 + rel as i64) as u32,
            FN_ASYNCFILE_CTX_TEARDOWN,
            "thunk 应跳 ctx 拆除 FUN_6f878ef0"
        );

        // 动作模型。
        assert_eq!(
            block_write_fail_action(false),
            BlockWriteFailAction::Noop,
            "会话门已 0→无动作"
        );
        assert_eq!(
            block_write_fail_action(true),
            BlockWriteFailAction::TeardownCtxThenClearGate,
            "会话门非 0→拆 ctx+清门"
        );
    });
}

// ---------------------------------------------------------------------------
// ⑥ 块头/载荷中继实参：块写入器恰两调用点（有界窗）+ 实参模型 + 游标对合
// ---------------------------------------------------------------------------

#[test]
fn block_relay_live_and_model() {
    with_pe(|pe| {
        // 窗界 = FUN_6f2f2a80 .. FUN_6f2f2c10（两登记址夹逼函数体）。
        let len = (FN_WRITE_FAIL_A - FN_BLOCK_WRITER) as usize;
        let w = win(pe, FN_BLOCK_WRITER, len);
        let relays = call_targets(w, FN_BLOCK_WRITER)
            .into_iter()
            .filter(|&(_, t)| t == FN_BIT_WRITE_RELAY)
            .count();
        assert_eq!(relays, 2, "块写入器体内应恰两处中继调用（头写+载荷写）");

        // 实参模型（事实④双实参钉死）。
        assert_eq!(
            BlockWriteRelay::Header.relay_len(0x1234),
            CHUNK_HEADER_LEN as u32,
            "头写长度恒 8"
        );
        assert_eq!(BlockWriteRelay::Header.relay_flag(), WRITE_FLAG_HEADER);
        assert_eq!(BlockWriteRelay::Payload.relay_len(0x1234), 0x1234);
        assert_eq!(BlockWriteRelay::Payload.relay_flag(), WRITE_FLAG_PAYLOAD);
        // 与游标推进对合：一块 = 头写 8 + 载荷写 len（+0x210/+0x214 双写步进）。
        let mut cur = FileOffsetCursor::new();
        cur.advance(BlockWriteRelay::Header.relay_len(100));
        cur.advance(BlockWriteRelay::Payload.relay_len(100));
        assert_eq!((cur.lo, cur.hi), (108, 0), "块边界=8+载荷长");
    });
}

// ---------------------------------------------------------------------------
// ② 控制分发器六路：活档调用面 + 分支模型
// ---------------------------------------------------------------------------

#[test]
fn control_dispatch_live_and_model() {
    with_pe(|pe| {
        let w = win(pe, FN_ASYNCFILE_CTL_DISPATCH, 0x1A0);
        let t = call_targets(w, FN_ASYNCFILE_CTL_DISPATCH);
        for expect in [
            FN_LOCK_A_ENTER,
            FN_LOCK_A_LEAVE,
            FN_SET_EVENT,
            FN_NOTIFY_BIND,
            FN_NOTIFY_CLEAR,
            FN_ASYNCFILE_COMPLETE_POST,
            FN_ASYNCFILE_REFCOUNT_DEC,
        ] {
            assert!(
                t.iter().any(|&(_, x)| x == expect),
                "控制分发器应含 call 0x{expect:08x}"
            );
        }
        // 六路分支模型（case1 空、case4/5 同支、缺省返 0）。
        assert_eq!(
            asyncfile_control_branch(0),
            AsyncFileControlBranch::BindNotify
        );
        assert_eq!(asyncfile_control_branch(1), AsyncFileControlBranch::Empty);
        assert_eq!(
            asyncfile_control_branch(2),
            AsyncFileControlBranch::ClearNotify
        );
        assert_eq!(asyncfile_control_branch(3), AsyncFileControlBranch::Wake);
        assert_eq!(
            asyncfile_control_branch(4),
            AsyncFileControlBranch::PostRelease
        );
        assert_eq!(
            asyncfile_control_branch(5),
            AsyncFileControlBranch::PostRelease
        );
        assert_eq!(
            asyncfile_control_branch(-1),
            AsyncFileControlBranch::Default
        );
        assert_eq!(asyncfile_control_branch(6), AsyncFileControlBranch::Default);
    });
}

// ---------------------------------------------------------------------------
// ⑥ RTTI 三链正名（§4 COL 直读）+ ctx 字段面常量交叉
// ---------------------------------------------------------------------------

#[test]
fn rtti_renaming_and_ctx_face() {
    with_pe(|pe| {
        // COL VA 与修饰名逐链（E-0092 §4 冻结值）。
        let (col, name) = rtti_name(pe, CSAVEGAME_VTABLE_VA);
        assert_eq!(col, 0x6fa7_5054);
        assert_eq!(name, ".?AVCSaveGame@@");
        let (col, name) = rtti_name(pe, NETGAMESTORE_VTABLE_VA);
        assert_eq!(col, 0x6fa8_1d38);
        assert_eq!(name, ".?AVNetGameStore@@", "存储层主表 RTTI 正名");
        let (col, name) = rtti_name(pe, CHUNKHEADER_RECYCLER_VTABLE_VA);
        assert_eq!(col, 0x6fa8_1ca4);
        assert_eq!(
            name, ".?AV?$TInstanceRecycler@UChunkHeader@NetGameStore@@@@",
            "8B 块头类型=NetGameStore::ChunkHeader（RTTI 直证）"
        );
    });
    // ctx 字段面常量交叉（纯）。
    assert_eq!(ASYNCFILE_CTX_SIZE, 200);
    assert_eq!(ASYNCFILE_CTX_ALLOC_LINE, 0x116);
    assert_eq!(ASYNCFILE_CTX_ALLOC_TAG, "AsyncFile.cpp");
    assert_eq!(ASYNCFILE_RECYCLER_INIT_ARGS, [8, 8]);
    assert_eq!(CTX_COMPLETED_SENTINEL_ZERO_OFF, 0xBC);
    assert_eq!(CTX_COMPLETED_SENTINEL_SELF_OFF, CTX_NODE_OFF_NOTIFY + 0xB0); // 0xC0
    assert_eq!(CTX_COMPLETED_SENTINEL_SELF_OFF, 0xC0);
    assert_eq!(CTX_COMPLETED_SENTINEL_NOT_SELF_OFF, 0xC4);
    assert_eq!(
        CTX_COMPLETED_SENTINEL_SELF_OFF,
        war3::save::CTX_COMPLETE_LIST_OFF,
        "哨兵自指槽即完成链表常量"
    );
    assert_eq!(ASYNCFILE_CTX_OFF_CRITICAL_SECTION, 0x3C);
    // 节点字段面全落 0x30 下限内。
    let max_field = [
        ASYNCFILEOP_OFF_LINK[1],
        ASYNCFILEOP_OFF_SEQ,
        ASYNCFILEOP_OFF_OFFSET[1],
        ASYNCFILEOP_OFF_OP_KIND,
        ASYNCFILEOP_OFF_EDX_PASSTHROUGH,
        ASYNCFILEOP_OFF_LEN,
        ASYNCFILEOP_OFF_ZERO,
        ASYNCFILEOP_OFF_FLAGS,
        ASYNCFILEOP_OFF_BUF,
    ]
    .into_iter()
    .max()
    .unwrap();
    assert_eq!(
        max_field + 4,
        ASYNCFILEOP_MIN_SIZE,
        "buf 槽右界=节点下限 0x30"
    );
}
