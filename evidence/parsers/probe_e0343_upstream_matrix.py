# probe_e0343_upstream_matrix.py
# E-0343 取证解析（v1，2026-12-26）：本地 GameCreate(0x10)/GameStart(0x1b) 上游输入两路矩阵
# 机械提取（只读既有 evidence/raw，零新 REA job、零运行期探针）：
# ① 分发器 6f3098d0 段 A 预门（0x10/0x15/0x1b）＋段 B 跳表条目（0x10→6f2f6f50、
#    0x1b→6f2f7a40）与门控谓词；② FAKE 站 6f30d7a0（6f2f… 之路无 0x10 记录时实际路径）；
# ③ 状态写方 6f312740/6f311d30/6f3128d0/6f312930/6f3107d0/6f310990；
# ④ 0x1b 上游 NetClient 生产者链 6f860100→6f850810→6f84cb60（体缺）→6f850ab0→6f0578d0；
# ⑤ 0x4009007e 通知通道 6f2bd430→6f30f560→6f30eda0→6f311ae0（与 0x1b 记录流不同通道）；
# ⑥ 运行期样本 e0342t-rt-record-queue-probe.jsonl.gz 机械解码（state/type 事件＋节点 hex 字段）。
# 输入：evidence/raw/*.json（按址取最短给定 raw 清单）、
#       evidence/experiments/e0342t-rt-record-queue-probe.jsonl.gz、
#       testdata/WarcraftIIIFrozenThrone/Game.dll（sha256 钉定）。
# 产物：evidence/summaries/e0343-upstream-matrix.txt
# 双跑同哈希：--write 产物 sha256 与 --check 复跑一致。
# 用法：python -I evidence/parsers/probe_e0343_upstream_matrix.py [--write|--check]
import gzip
import hashlib
import json
import os
import sys

sys.stdout.reconfigure(encoding="utf-8")
ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
RAWD = os.path.join(ROOT, "evidence", "raw")
EXP = os.path.join(ROOT, "evidence", "experiments")
OUT = os.path.join(ROOT, "evidence", "summaries", "e0343-upstream-matrix.txt")
GAME = os.path.join(ROOT, "testdata", "WarcraftIIIFrozenThrone", "Game.dll")
SUBJ = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

# (地址, 角色, 谓词[(名, 正则)])；正则对 lower(伪码+callers) 匹配
SPEC = [
    ("0x6f3098d0", "记录分发器（段A预门/段B跳表）", [
        ("case0x10_wrap_6f2f6f50", r"6f2f6f50"),
        ("case0x10_name_CNetEventGameCreate", r"cneteventgamecreate"),
        ("case0x1b_wrap_6f2f7a40", r"6f2f7a40"),
        ("case0x1b_name_CNetEventGameStart", r"cneteventgamestart"),
        ("case0x1c_wrap_6f2f7850", r"6f2f7850"),
        ("gate_slot_eq_env610", r"uvar5 == \*\(uint \*\)\(in_ecx \+ 0x610\)"),
        ("gate_state_lt1_for_0x10", r"0 < \*\(int \*\)\(uvar5 \* 0x304 \+ 0x278 \+ in_ecx\)"),
        ("cb_6f3107d0_on_case0x10", r"6f3107d0"),
        ("cb_6f310990_on_case0x1b", r"6f310990"),
        ("gate_state_eq1_for_0x1b", r"0x278\) == 1"),
        ("latch_env610_eq1", r"\*\(undefined4 \*\)\(in_ecx \+ 0x610\) = 1"),
        ("latch_1c74_from_ac4", r"in_ecx \+ 0xac4"),
        ("tag_pool_none_zero", r"0x4c4f4f50"),
        ("recordstate_1_on_0x1b", r"fun_6f3128d0\(1\)"),
        ("replaystate_3_on_0x1b", r"fun_6f312930\(3\)"),
        ("replaystate_2_on_0x1b", r"fun_6f312930\(2\)"),
        ("temp_replay_write", r"fun_6f2f3000"),
        ("tail_1b_115750", r"fun_6f311750\(0x1b"),
    ]),
    ("0x6f30ade0", "队列走查（6f307980→6f3098d0→6f307880）", [
        ("calls_6f307980", r"6f307980"),
        ("calls_6f3098d0", r"6f3098d0"),
        ("calls_6f307880", r"6f307880"),
        ("env_f40_head", r"0xf40"),
        ("env_173c_1744_gate", r"0x173c"),
    ]),
    ("0x6f30d7a0", "FAKE 站（状态 0→2；0x10 等效直调）", [
        ("gate_state_eq0", r"0x278\) == 0"),
        ("writes_288_28c_1", r"0x288\) = 1"),
        ("copy_2e_dwords_13c", r"0x13c"),
        ("net_slot_6f306e60_arg1_1", r"fun_6f306e60\(1,"),
        ("writes_2dc", r"0x2dc"),
        ("setgamestate_2", r"fun_6f312740\(2\)"),
        ("ret_1_else_0", r"return 0"),
    ]),
    ("0x6f2f6f50", "0x10 记录包装体 CNetEventGameCreate", [
        ("class_key_40090073", r"0x40090073"),
        ("vt18_send_gate", r"0x18"),
        ("name", r"cneteventgamecreate"),
        ("typed_read_6f83e290", r"6f83e290"),
        ("dual_observer_6f30ada0", r"6f30ada0"),
        ("parse_err_6f310e40", r"6f310e40"),
    ]),
    ("0x6f3107d0", "0x10 回调（kind==1→写描述符+SetGameState 1）", [
        ("gate_evt14_eq1", r"0x14\) == 1"),
        ("writes_288_1", r"0x288 \+ ivar2\) = 1"),
        ("writes_28c_1", r"0x28c \+ ivar2\) = 1"),
        ("copy_2e_dwords_13c", r"0x13c"),
        ("net_slot_byte_18", r"0x18\)"),
        ("calls_6f306e60", r"6f306e60"),
        ("writes_2dc", r"0x2dc"),
        ("setgamestate_1", r"fun_6f312740\(1\)"),
        ("kind_ne1_6f8401c0_ec", r"6f8401c0"),
    ]),
    ("0x6f2f7a40", "0x1b 记录包装体 CNetEventGameStart", [
        ("class_key_4009007e", r"0x4009007e"),
        ("vt18_send_gate", r"0x18"),
        ("name", r"cneteventgamestart"),
        ("dual_observer", r"6f30ada0"),
    ]),
    ("0x6f310990", "0x1b 回调（kind==1→6f3121c0+SetGameState 3）", [
        ("gate_evt14_eq1", r"0x14\) == 1"),
        ("calls_6f3121c0", r"6f3121c0"),
        ("setgamestate_3", r"fun_6f312740\(3\)"),
    ]),
    ("0x6f312740", "CNetSession::SetGameState（写 env+slot*0x304+0x278）", [
        ("reads_270", r"\+ 0x270\)"),
        ("writes_270", r"\*\(int \*\)\(in_ecx \+ 0x270\) = param_1"),
        ("same_state_ok", r"param_1 == ivar1"),
        ("case0_any", r"case 0:"),
        ("case1_2_cur0", r"ivar1 == 0"),
        ("case3_cur1", r"ivar1 == 1"),
        ("case4_cur_3_5_6", r"ivar1 == 3"),
        ("case5_cur_4_6", r"ivar1 == 4"),
        ("case6_cur5", r"ivar1 == 5"),
        ("reject_log", r"setgamestate \(from %s to %s\)"),
    ]),
    ("0x6f311d30", "记录复位站（写 prev+SetGameState 0）", [
        ("copies_270_to_274", r"0x274"),
        ("setgamestate_0", r"fun_6f312740\(0\)"),
        ("clear_27c_284", r"0x27c"),
    ]),
    ("0x6f3128d0", "CNetData::SetRecordState（写 env+0xbe4）", [
        ("reads_be4", r"0xbe4"),
        ("from_%s_to_%s", r"setrecordstate \(from %s to %s\)"),
        ("allow_0", r"param_1 != 0"),
        ("allow_1_from_0", r"param_1 != 1 \|\| \(\*\(int \*\)\(in_ecx \+ 0xbe4\) != 0\)"),
        ("ret0_on_illegal", r"return 0"),
        ("writes_be4", r"0xbe4\) = param_1"),
    ]),
    ("0x6f312930", "SetReplayState（写 env+0x614）", [
        ("reads_614", r"0x614"),
        ("case1_from_0_1", r"ivar1 != 1"),
        ("case2_from_1", r"ivar1 == 1"),
        ("case3_from_0", r"ivar1 == 0"),
        ("case4_from_2_3", r"ivar1 != 2"),
        ("writes_614", r"0x614\) = param_1"),
        ("reject_log", r"setreplaystate \(from %s to %s\)"),
    ]),
    ("0x6f30cd70", "tag 门（POOL/NONE→0 否则 1）", [
        ("tag_pool", r"0x4c4f4f50"),
        ("tag_none", r"0x4e4f4e45"),
    ]),
    ("0x6f306e60", "网槽表插入（返回 (param_1-1)|0x80）", [
        ("ret_b9_or_0x80", r"0x80"),
        ("write_node_type", r"\*\(byte \*\)\(puvar7 \+ 6\) = bvar2"),
        ("copy_4_dwords", r"0x19"),
        ("copy_name_max8", r"bvar2 < 9"),
    ]),
    ("0x6f2f3000", "TempReplay 头写（+0x230/+0x234/+0x238）", [
        ("writes_230_234_238", r"0x230"),
        ("writes_234", r"0x234"),
        ("writes_238", r"0x238"),
        ("tail_6f78be30", r"6f78be30"),
    ]),
    ("0x6f30ada0", "双观察者分发（[this+4]+0x10 ∨ [this+0x10]+0x10）", [
        ("two_ifaces", r"0x10\)"),
    ]),
    ("0x6f302160", "槽记录 ctor（+0x270=0,+0x278=1）", [
        ("zero_270", r"0x270"),
        ("set_278_1", r"0x278\) = 1"),
    ]),
    ("0x6f30b8c0", "EvtSched 槽 0x18 回调（记录入队）", [
        ("tag_none_drop", r"0x4e4f4e45"),
        ("type_lt_40_else_ff", r"0x40"),
        ("calls_6f30b940", r"6f30b940"),
        ("calls_6f83ff00", r"6f83ff00"),
    ]),
    ("0x6f30b940", "记录入队原子", [
        ("calls_6f30fbb0", r"6f30fbb0"),
        ("type_gate_40", r"0x40"),
        ("credit_225c", r"0x225c"),
        ("tail_6f30b920", r"6f30b920"),
    ]),
    ("0x6f2bd430", "装载屏槽55 体（0x4009007e 通知尾）", [
        ("calls_6f30f560", r"6f30f560"),
        ("writes_1f4", r"\+ 0x1f4\)|\+ 500\)"),
        ("calls_6f30eda0", r"6f30eda0"),
        ("teardown_5378_537c", r"6fbe5378"),
    ]),
    ("0x6f30f560", "[env+0x610] getter（通知载荷）", [
        ("reads_610", r"0x610"),
    ]),
    ("0x6f30eda0", "通知原语（键/值→6f311ae0）", [
        ("tail_6f311ae0", r"6f311ae0"),
    ]),
    ("0x6f311ae0", "通知尾跳（[sess+0x10] vt[2]）", [
        ("vt_10_8", r"in_ecx \+ 0x10\) \+ 8"),
    ]),
    ("0x6f850810", "0x1b provider 包装（唯一 raiser 6f860100）", [
        ("calls_6f84cb60_1b", r"6f84cb60\(0x1b"),
    ]),
    ("0x6f84cb60", "0x1b builder（体未在库，只有 callers）", []),
    ("0x6f84c1c0", "builder 发送原语（体未在库，只有 callers）", []),
    ("0x6f8504b0", "0x10 provider 包装（三 raiser）", [
        ("calls_6f84c1c0_10", r"6f84c1c0\(0x10"),
        ("copy_2e_dwords", r"0x2e"),
    ]),
    ("0x6f860100", "NetClient cb2 op 0x0b 收包体（0x1b 发送上游）", [
        ("decode_6f8533e0", r"6f8533e0"),
        ("gate_130_lt6", r"0x130\) < 6"),
        ("clears_864b80", r"6f864b80"),
        ("calls_850810_1", r"6f850810\(1\)"),
        ("state_6", r"6f85c620"),
    ]),
    ("0x6f85b2e0", "NetClient::Game vt+0x2c（0x10 raiser①）", [
        ("calls_6f8504b0", r"6f8504b0"),
        ("calls_6f857f60", r"6f857f60"),
        ("writes_130_via_85c620", r"6f85c620"),
    ]),
    ("0x6f85b740", "退场清理（0x10 raiser②）", [
        ("calls_6f8504b0", r"6f8504b0"),
        ("gate_244", r"0x244"),
        ("gate_130_lt3", r"0x130\) < 3"),
    ]),
    ("0x6f85f790", "cb2 op 0x02 收包（0x10 raiser③）", [
        ("calls_6f8504b0", r"6f8504b0"),
        ("gate_130_lt3", r"0x130\) < 3"),
        ("gate_244", r"0x244"),
    ]),
    ("0x6f850ab0", "EvtSched 事件投递原语（槽 0x18）", [
        ("type_param_to_local_14", r"local_14 = param_1"),
        ("store_vt28_data_len_alloc", r"0x28\)\)"),
        ("calls_6f0578d0", r"6f0578d0"),
        ("slot_len_arg_0x14", r"0x14"),
    ]),
    ("0x6f859e60", "0x1c 上游全员装载检查（callers 2 NetClient）", [
        ("walk_11c", r"0x11c"),
        ("flag_80_bit1", r"0x80"),
        ("calls_6f850780", r"6f850780"),
        ("tail_6f85c620", r"6f85c620"),
    ]),
    ("0x6f850780", "0x1c thunk（push 0x1c→6f84c9a0）", [
        ("push_1c", r"0x1c"),
        ("calls_6f84c9a0", r"6f84c9a0"),
    ]),
    ("0x6f84c9a0", "0x1c builder（6f84f9f0 序列化→6f850ab0）", [
        ("calls_6f850ab0", r"6f850ab0"),
        ("store_vftable", r"cdatastore"),
    ]),
    ("0x6f0578d0", "EvtSched 线程事件队投递（槽号/ctx 桶）", [
        ("slot_arg", r"0x2c"),
        ("calls_6f05b2b0", r"6f05b2b0"),
    ]),
    ("0x6f05b2b0", "线程事件队入链（item+0xc=slot）", [
        ("item_c_slot_from_edx", r"0xc\) = in_edx"),
        ("copy_item_10", r"0x10"),
    ]),
    ("0x6f05ae90", "事件槽派发（回调 [node+8]）", [
        ("cb_node_8", r"\+ 8"),
        ("slot_groups", r"0xc"),
    ]),
    ("0x6f30e540", "EvtSched 槽 0x18/0x19 回调注册体", [
        ("thunk_6f161340", r"thunk_fun_6f161340"),
        ("calls_6f057a90", r"6f057a90"),
        ("langid_22c4_write", r"0x22c4"),
    ]),
    ("0x6f30d640", "EvtSched 三槽拆除体", [
        ("unreg_5_18_19", r"6f058060"),
        ("calls_6f30d6f0", r"6f30d6f0"),
    ]),
    ("0x6f30ff00", "世界时钟泵（状态≥4 开走时门）", [
        ("calls_ade0_0", r"6f30ade0\(0\)"),
        ("gate_614_eq2", r"0x614\) == 2"),
        ("gate_278_lt4", r"0x278\) < 4"),
        ("budget_2250", r"0x2250"),
        ("ticks_1c70_plus5", r"0x1c70"),
    ]),
    ("0x6f30f600", "写当前会话槽指针（6f282fc0 上游）", [
        ("slot_stride_304", r"0x304"),
        ("writes_2f8", r"0x2f8"),
    ]),
]

ASM_SET = {"0x6f30e540", "0x6f30d640"}
ASM_PREDS = {
    "0x6f30e540": [("reg_id5_6f30c8c0", r"6f30c8c0"), ("reg_18_6f30b8c0", r"6f30b8c0"),
                   ("reg_19_6f306fd0", r"6f306fd0"), ("calls_6f057a90", r"6f057a90")],
    "0x6f30d640": [("unreg_6f058060", r"6f058060"), ("calls_6f30d6f0", r"6f30d6f0")],
}
EXTRA_CALLER_ADDRS = [
    "0x6f84cb60", "0x6f84c1c0", "0x6f850810", "0x6f8504b0", "0x6f860100",
    "0x6f30ada0", "0x6f30eda0", "0x6f30ed20", "0x6f30f560", "0x6f30d7a0",
    "0x6f859e60", "0x6f30e540", "0x6f30b940", "0x6f30ade0",
]


def sha_file(path):
    h = hashlib.sha256()
    with open(path, "rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def raw_items(raw):
    for r in raw.get("results", []):
        c = r.get("call", {})
        try:
            j = json.loads(r["result"]["content"][0]["text"])
        except Exception:
            continue
        yield c.get("tool"), c.get("args") or {}, j.get("normalized_result")


_catalog = None


def catalog():
    global _catalog
    if _catalog is not None:
        return _catalog
    cat = {}
    for fn in sorted(os.listdir(RAWD)):
        if not fn.endswith(".json"):
            continue
        path = os.path.join(RAWD, fn)
        try:
            raw = json.load(open(path, encoding="utf-8"))
        except Exception:
            continue
        for tool, args, nr in raw_items(raw):
            a = json.dumps(args).lower()
            for addr, _role, _pred in SPEC:
                if addr[2:] not in a:
                    continue
                ent = cat.setdefault(addr, {"pc": [], "bd": [], "callers": []})
                if tool == "procedure_pseudo_code" and nr:
                    ent["pc"].append((len(str(nr)), fn, str(nr)))
                elif tool == "batch_decompile" and isinstance(nr, dict):
                    for it in nr.get("items", []):
                        if str(it.get("address", "")).lower() == addr:
                            ps = it.get("pseudocode")
                            if ps:
                                ent["bd"].append((len(ps), fn, ps))
                elif tool == "procedure_callers" and nr:
                    ent["callers"].append((len(str(nr)), fn, nr))
                elif tool == "procedure_assembly" and nr and addr in ASM_SET:
                    ent.setdefault("asm", []).append((len(str(nr)), fn, str(nr)))
    _catalog = cat
    return cat


def pick(lines):
    if not lines:
        return None
    lines = sorted(lines, key=lambda x: (-x[0], x[1]))
    return lines[0]


def build():
    g = sha_file(GAME)
    out = []
    out.append("# E-0343 上游输入两路矩阵—机械提取摘要（probe_e0343_upstream_matrix.py v1）")
    out.append(f"subject_game_dll_sha256={g}")
    out.append(f"subject_expected={SUBJ} match={g == SUBJ}")
    out.append("")
    cat = catalog()
    used = set()
    for addr, role, preds in SPEC:
        ent = cat.get(addr, {})
        best = pick(ent.get("pc")) or pick(ent.get("bd"))
        out.append(f"## {addr} | {role}")
        if not best:
            out.append("body: (none in library)")
            body = ""
        else:
            ln, fn, txt = best
            used.add(fn)
            out.append(f"body_raw=evidence/raw/{fn} len={ln} sha256={sha_file(os.path.join(RAWD, fn))}")
            body = txt
        cl = pick(ent.get("callers"))
        if cl:
            ln, fn, nr = cl
            used.add(fn)
            out.append(f"callers_raw=evidence/raw/{fn} sha256={sha_file(os.path.join(RAWD, fn))}")
            out.append("callers=" + json.dumps(nr, ensure_ascii=False, sort_keys=True)[:1200])
        hay = (body + "\n" + (json.dumps(cl[2]) if cl else "")).lower()
        for name, rx in preds:
            import re
            out.append(f"  pred {name}={bool(re.search(rx, hay))}")
        if addr in ASM_SET:
            asm = pick(ent.get("asm"))
            if asm:
                ln, fn, txt = asm
                used.add(fn)
                out.append(f"asm_raw=evidence/raw/{fn} len={ln} sha256={sha_file(os.path.join(RAWD, fn))}")
                low = txt.lower()
                for name, rx in ASM_PREDS[addr]:
                    out.append(f"  asm_pred {name}={bool(re.search(rx, low))}")
            else:
                out.append("asm: (none in library)")
        out.append("")
    out.append("# 附：独立 callers 复核（地址→callers raw）")
    for addr in EXTRA_CALLER_ADDRS:
        ent = cat.get(addr, {})
        cl = pick(ent.get("callers"))
        if cl:
            ln, fn, nr = cl
            out.append(f"{addr} callers_raw=evidence/raw/{fn} file_sha256={sha_file(os.path.join(RAWD, fn))}")
            out.append("  " + json.dumps(nr, ensure_ascii=False, sort_keys=True)[:600])
    out.append("")
    gz = os.path.join(EXP, "e0342t-rt-record-queue-probe.jsonl.gz")
    out.append("# 运行期样本 e0342t-rt-record-queue-probe.jsonl.gz 机械解码")
    out.append(f"sha256={sha_file(gz)}")
    with gzip.open(gz, "rt", encoding="utf-8") as f:
        for line in f:
            line = line.strip()
            if not line:
                continue
            e = json.loads(line)
            ev = e.get("ev")
            if ev == "state":
                out.append(f"state t={e.get('t')} st={e.get('st')} iters={e.get('iters')} scr={e.get('scr')}")
            elif ev == "type":
                node = bytes.fromhex(e.get("node", ""))
                fields = ""
                if len(node) >= 0x18:
                    d8 = int.from_bytes(node[8:12], "little")
                    d12 = int.from_bytes(node[12:16], "little")
                    d16 = int.from_bytes(node[16:20], "little")
                    d20 = int.from_bytes(node[20:24], "little")
                    fields = (
                        f" node+8=0x{d8:08x} node+0xc(len)={d12} node+0x10=0x{d16:x}"
                        f" node+0x14(u32)=0x{d20:08x} byte+0x14(type)={node[0x14]}"
                        f" byte+0x15(flag)={node[0x15]}"
                    )
                out.append(
                    f"type t={e.get('t')} type={e.get('type')} flag={e.get('flag')}"
                    f" state={e.get('state')} depth={e.get('depth')}{fields}"
                )
            elif ev == "summary":
                st = e.get("seen_types", {})
                keys = sorted(st.keys())
                out.append(
                    f"summary iters={e.get('iters')} reached4={e.get('reached4')}"
                    + " seen_types={"
                    + ", ".join(f"{k}:{st[k]}" for k in keys)
                    + "}"
                )
    out.append("")
    out.append("# 本摘要引用 raw 文件 sha256 清单")
    for fn in sorted(used):
        out.append(f"{sha_file(os.path.join(RAWD, fn))}  evidence/raw/{fn}")
    return "\n".join(out) + "\n"


def main():
    mode = None
    for a in sys.argv[1:]:
        if a in ("--write", "--check"):
            mode = a
    text = build()
    data = text.encode("utf-8")
    h = hashlib.sha256(data).hexdigest()
    if mode == "--write":
        os.makedirs(os.path.dirname(OUT), exist_ok=True)
        with open(OUT, "wb") as f:
            f.write(data)
        print(f"WROTE {OUT} bytes={len(data)} sha256={h}")
    elif mode == "--check":
        old = open(OUT, "rb").read()
        print(f"CHECK bytes={len(data)} sha256={h} old_sha256={hashlib.sha256(old).hexdigest()} same={old == data}")
        sys.exit(0 if old == data else 1)
    else:
        print(text)
        print(f"sha256={h} bytes={len(data)}")


if __name__ == "__main__":
    main()
