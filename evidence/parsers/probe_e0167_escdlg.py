# probe_e0167_escdlg.py v1 — E-0167 总装探针：A1 三子页切换体 + A2 CEscMenu/ConfirmDialog 类面
# 输入：Game.dll 活档 + 本刀 4 份 raw（e0167a-d）+ 库内 raw（e116a/e116b=E-0120、e64a=E-0064、e162a=E-0162，零桥复读）
#       + War3Patch.mpq（FDF 面板树，sha256 对 E-0130 锚核验，复用 probe_e0167_fdf_panels 逻辑）。
# 断言面：五类 RTTI/vtable/ctor 写站、slot3 case 表锚、键接线常量、tab 核心字段映射、
#         slot55 逐字段名（汇编 MOV ECX/PUSH 名 VA 恢复）×FDF 帧名互证。
# 纯读、确定性（无时间戳）；python -I 双跑同哈希。用法:
#   python -I probe_e0167_escdlg.py <Game.dll> <War3Patch.mpq> <raws_dir> <out.txt>
import hashlib
import json
import re
import struct
import sys

GAME_SHA = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

RAWS = {
    "e167a": "out-20261112014643-e0167a-escdlg-faces-kmcc.json",
    "e167b": "out-20261112014821-e0167b-escdlg-bodies-c9ss.json",
    "e167c": "out-20261112015245-e0167c-escdlg-showpath-kn57.json",
    "e167d": "out-20261112015811-e0167d-slot55-asm-r4de.json",
    "e116a": "out-20261111083241-e116a-optcases-4rzi.json",   # E-0120（库内）
    "e116b": "out-20261111083308-e116b-optinner-h5t4.json",   # E-0120（库内）
    "e64a":  "out-20261110134412-e64a-overrides-nrdw.json",   # E-0064（库内）
    "e162a": "out-20261112000340-e162a-title-trigger-8sm8.json",  # E-0162（库内，只读）
}


def load_raw(rawdir, key):
    with open(rawdir + "\\" + RAWS[key], "rb") as f:
        data = f.read()
    return json.loads(data.decode("utf-8")), hashlib.sha256(data).hexdigest()


def raw_bodies(d):
    """batch_decompile 与 procedure_pseudo_code 两形统一抽 (addr -> pseudocode)。"""
    out = {}
    subjects = []
    for r in d.get("results", []):
        res = r.get("result", {})
        for ct in (res.get("content") or []):
            if not isinstance(ct, dict):
                continue
            try:
                j = json.loads(ct.get("text", ""))
            except Exception:
                continue
            if not isinstance(j, dict):
                continue
            subj = j.get("subject", {})
            if isinstance(subj, dict):
                dig = (subj.get("digest") or {}).get("sha256", "")
                subjects.append(dig)
            nr = j.get("normalized_result")
            if isinstance(nr, str):
                proc = (r.get("call", {}).get("args", {}) or {}).get("procedure", "?")
                out.setdefault(str(proc).lower(), nr)
            elif isinstance(nr, dict):
                for it in (nr.get("items") or []):
                    if isinstance(it, dict) and it.get("pseudocode"):
                        out[str(it.get("address", "")).lower()] = it["pseudocode"]
    return out, subjects


def raw_asms(d):
    out = {}
    for r in d.get("results", []):
        if r.get("call", {}).get("tool") != "procedure_assembly":
            continue
        proc = str(r["call"]["args"].get("procedure", "?")).lower()
        for ct in (r.get("result", {}).get("content") or []):
            try:
                j = json.loads(ct.get("text", ""))
            except Exception:
                continue
            nr = j.get("normalized_result")
            if isinstance(nr, str):
                out.setdefault(proc, nr)
    return out


class Bin:
    def __init__(self, path):
        self.blob = open(path, "rb").read()
        pe = struct.unpack_from("<I", self.blob, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.blob, pe + 6)[0]
        opt = pe + 24
        self.ib = struct.unpack_from("<I", self.blob, opt + 28)[0]
        st = opt + struct.unpack_from("<H", self.blob, pe + 20)[0]
        self.secs = []
        for i in range(nsec):
            off = st + i * 40
            nm = self.blob[off:off + 8].rstrip(b"\0").decode("latin1")
            vs, va, rs, ra = struct.unpack_from("<IIII", self.blob, off + 8)
            self.secs.append((nm, self.ib + va, vs, ra, rs))

    def where(self, va):
        for nm, sva, vs, ra, rs in self.secs:
            if sva <= va < sva + max(vs, rs):
                return nm
        return "?"

    def read(self, va, n):
        for nm, sva, vs, ra, rs in self.secs:
            if sva <= va < sva + rs:
                o = ra + (va - sva)
                return self.blob[o:o + n]
        return b""

    def cstr(self, va, cap=64):
        b = self.read(va, cap)
        return b.split(b"\0")[0].decode("latin1", "replace")

    def find_all(self, val, secnames):
        pat = struct.pack("<I", val)
        res = []
        for nm, sva, vs, ra, rs in self.secs:
            if nm not in secnames:
                continue
            data = self.blob[ra:ra + rs]
            start = 0
            while True:
                i = data.find(pat, start)
                if i < 0:
                    break
                res.append(sva + i)
                start = i + 1
        return res

    def rtti_vtables(self, name_b):
        """TD -> COL -> vtable 槽数（rtti_vtable.py 同法）。"""
        tds = []
        for nm, sva, vs, ra, rs in self.secs:
            data = self.blob[ra:ra + rs]
            start = 0
            while True:
                i = data.find(name_b + b"\0", start)
                if i < 0:
                    break
                va = sva + i
                if self.where(va - 8) in (".data", ".rdata"):
                    tds.append(va - 8)
                start = i + 1
        out = []
        for td in tds:
            for cref in self.find_all(td, (".rdata", ".data")):
                col = cref - 12
                raw = self.read(col, 16)
                if len(raw) < 16:
                    continue
                sig, off_, cdoff, ptd = struct.unpack("<IIII", raw)
                if sig != 0 or ptd != td:
                    continue
                for vtp in self.find_all(col, (".rdata", ".data")):
                    vt = vtp + 4
                    n = 0
                    b2 = self.read(vt, 4 * 200)
                    for k in range(200):
                        f = struct.unpack_from("<I", b2, k * 4)[0]
                        if self.where(f) != ".text":
                            break
                        n += 1
                    out.append((td, col, vt, n))
        return out

    def vt_slot(self, vt, idx):
        d = self.read(vt, 4 * (idx + 1))
        return struct.unpack("<%dI" % (idx + 1), d)[idx] if idx >= 0 and len(d) >= 4 * (idx + 1) else None


# ── FDF 面板树（复用 probe_e0167_fdf_panels 的档读取核心，E-0130 锚核验） ──

def fdf_frames(mpq_path):
    sys.path.insert(0, __file__.rsplit("\\", 1)[0])
    from probe_e0167_fdf_panels import Archive, E0130_ANCHORS, strip_comments, tokenize, parse_frames
    ar = Archive(mpq_path)
    trees = {}
    checks = []
    for path, (size, sha) in E0130_ANCHORS.items():
        data = ar.read_file(path)
        ok = data is not None and len(data) == size and hashlib.sha256(data).hexdigest() == sha
        checks.append((path, ok))
        if data is None:
            trees[path] = []
            continue
        toks = tokenize(strip_comments(data.decode("latin-1")))
        trees[path] = parse_frames(toks)
    return trees, checks


def main(game, mpq, rawdir, out):
    bin_ = Bin(game)
    lines = []
    A = lines.append
    fails = []

    def chk(cond, label):
        if not cond:
            fails.append(label)
        return cond

    game_sha = hashlib.sha256(open(game, "rb").read()).hexdigest()
    A("E-0167 总装摘要（目标 Game.dll sha256 %s 校验=%s）" % (game_sha[:16], "过" if game_sha == GAME_SHA else "不过!!"))

    # ── 1. raw subject 逐份钉 ──
    bodies = {}
    asms = {}
    raw_shas = {}
    for k in RAWS:
        d, sha = load_raw(rawdir, k)
        raw_shas[k] = sha
        b, subs = raw_bodies(d)
        for kk, vv in b.items():
            bodies.setdefault(kk, vv)
        for kk, vv in raw_asms(d).items():
            asms.setdefault(kk, vv)
        n_ok = sum(1 for s in subs if s == GAME_SHA)
        A("raw %-6s sha256 %s…  subject 钉 Game.dll %d/%d" % (k, sha[:12], n_ok, len(subs)))
        if subs and n_ok != len(subs):
            fails.append("raw %s subject 未全钉" % k)

    # ── 2. RTTI/vtable/ctor 定位断言 ──
    RTTI_EXPECT = {
        b".?AVCEscMenu@@": (0x6f990610, 11, [0x6f380082]),
        b".?AVCEscMenuMainPanel@@": (0x6f9901c8, 57, [0x6f380347, 0x6f386b7b]),
        b".?AVCEscMenuOptionsPanel@@": (0x6f9902d8, 57, [0x6f380504]),
        b".?AVCEscMenuSaveGamePanel@@": (0x6f990500, 57, [0x6f380764]),
        b".?AVCOptionsConfirmDialog@@": (0x6f979194, 59, [0x6f288db4]),
        b".?AVCGameOverMenu@@": (0x6f990d20, 11, []),  # 已知锚校验（E-0084 增补/E-0089）
    }
    A("")
    A("== A2-1 RTTI/vtable/ctor（零桥活档：TD->COL->vtable->槽连扫->.text 写站）")
    for name, (evt, nslot, writes) in RTTI_EXPECT.items():
        vts = bin_.rtti_vtables(name)
        hit = [t for t in vts if t[2] == evt and t[3] == nslot]
        A("  %-30s vtable %08x %d 槽  命中=%s" % (name.decode(), evt, nslot, "过" if hit else "不过!!"))
        chk(bool(hit), "RTTI %s" % name.decode())
        for w in writes:
            sites = [s for s in bin_.find_all(evt, (".text",))]
            A("    .text 写站 %08x 在列=%s（全写站 %s）" % (w, "过" if w in sites else "不过!!",
              ",".join(hex(s) for s in sites)))
            chk(w in sites, "写站 %x %s" % (w, name.decode()))

    # ── 3. slot 值断言（零桥直读）+ slot3 case 锚 ──
    A("")
    A("== A2-2 vtable 关键槽（零桥直读）")
    SLOT_EXPECT = [
        ("CEscMenu", 0x6f990610, {3: 0x6f39fd60, 1: 0x6f38a2d0}),
        ("CEscMenuMainPanel", 0x6f9901c8, {3: 0x6f39fd80, 21: 0x6f3a2de0, 55: 0x6f3940e0}),
        ("CEscMenuOptionsPanel", 0x6f9902d8, {3: 0x6f39feb0, 21: 0x6f3a2df0, 27: 0x6f3a2ae0, 55: 0x6f394700}),
        ("CEscMenuSaveGamePanel", 0x6f990500, {3: 0x6f39ffe0, 21: 0x6f3a2e00, 27: 0x6f3a2af0, 55: 0x6f395480}),
        ("COptionsConfirmDialog", 0x6f979194, {3: 0x6f296830, 21: 0x6f2978b0, 27: 0x6f297520, 58: 0x6f296160}),
    ]
    for nm, vt, slots in SLOT_EXPECT:
        for idx, val in slots.items():
            got = bin_.vt_slot(vt, idx)
            A("  %-22s slot%-3d = %08x 期望 %08x %s" % (nm, idx, got, val, "过" if got == val else "不过!!"))
            chk(got == val, "slot %s %d" % (nm, idx))

    # ── 4. slot55 逐字段名恢复（汇编） ──
    A("")
    A("== A1/A2-3 slot55 逐字段名（汇编 MOV ECX/PUSH 名 VA + 活档字符串，×FDF 帧名互证）")
    trees, fchecks = fdf_frames(mpq)
    fdf_names = {}
    for path, frames in trees.items():
        fdf_names[path] = set(f[2] for f in frames)
    for path, ok in fchecks:
        A("  FDF %s 锚核验=%s" % (path, "过" if ok else "不过!!"))
        chk(ok, "FDF %s" % path)

    def asm_field_names(asm_text, this_reg):
        """状态机：CALL 6f09ef40/6f39b950/990/9c0 激活 (name,evt)；
        发射点=CALL 6f2ac530（ECX=LEA 字段址，值=栈上帧柄）或 MOV dword ptr [this+off],EAX/ESI。
        名源=MOV ECX,<名VA>（直调形）或 PUSH <名VA>+PUSH <evt>（助手形）。"""
        rows = []
        lines_a = []
        for l in asm_text.split("\n"):
            l = l.strip()
            if ": " in l:  # 剥 “0xADDR: ” 前缀
                l = l.split(": ", 1)[1].strip()
            lines_a.append(l)
        pend_name = None
        pend_evt = None
        act_name = None
        act_evt = None
        last_lea_off = None
        HELPERS = ("CALL 0x6f09ef40", "CALL 0x6f39b950", "CALL 0x6f39b990", "CALL 0x6f39b9c0")
        for l in lines_a:
            if l.startswith("MOV ECX, 0x"):
                pend_name = int(l.split("0x")[1].split()[0], 16)
                pend_evt = None
                continue
            if l.startswith("PUSH 0x"):
                v = int(l.split("0x")[1].split()[0], 16)
                if v >= 0x6f900000:  # 名串 VA（.rdata/.data 帧名带）
                    pend_name = v
                else:
                    pend_evt = v
                continue
            m_lea = None
            if l.startswith("LEA ") and ("[%s + 0x" % this_reg) in l:
                m_lea = int(l.split("[%s + 0x" % this_reg)[1].split("]")[0], 16)
                last_lea_off = m_lea
                continue
            if any(h in l for h in HELPERS):
                act_name = pend_name
                act_evt = pend_evt
                pend_evt = None
                continue
            if "CALL 0x6f2ac530" in l:
                if act_name is not None and last_lea_off is not None:
                    rows.append((last_lea_off, act_name, act_evt))
                act_name = None
                act_evt = None
                continue
            if l.startswith("MOV dword ptr [%s + 0x" % this_reg) and re.search(r", E(?:AX|BX|CX|DX|SI|DI|BP)$", l):
                off = int(l.split("[%s + 0x" % this_reg)[1].split("]")[0], 16)
                if act_name is not None:
                    rows.append((off, act_name, act_evt))
                    act_name = None
                    act_evt = None
                continue
        return rows

    SLOT55 = [
        ("COptionsMenu/FUN_6f2902c0", "0x6f2902c0", "ESI", "UI\\FrameDef\\Glue\\OptionsMenu.fdf"),
        ("CEscMenuMainPanel/FUN_6f3940e0", "0x6f3940e0", "EDI", "UI\\FrameDef\\UI\\EscMenuMainPanel.fdf"),
        ("CEscMenuOptionsPanel/FUN_6f394700", "0x6f394700", "ESI", "UI\\FrameDef\\UI\\EscMenuOptionsPanel.fdf"),
        ("CEscMenuSaveGamePanel/FUN_6f395480", "0x6f395480", "EDI", "UI\\FrameDef\\UI\\EscMenuSaveGamePanel.fdf"),
    ]
    for label, key, reg, fdf in SLOT55:
        asm = asms.get(key)
        if not asm:
            A("  %s : 汇编缺失!!" % label)
            fails.append("asm %s" % key)
            continue
        rows = asm_field_names(asm, reg)
        A("  -- %s（%d 字段）" % (label, len(rows)))
        for off, name_va, evt in rows:
            nm = bin_.cstr(name_va) if name_va else "?"
            infdf = nm in fdf_names.get(fdf, set())
            A("    +0x%-4x %-34s evt=%s  inFDF=%s" % (off, nm, ("0x%x" % evt) if evt is not None else "-", "过" if infdf else ("??" if nm == "?" else "非(非FDF帧名?)")))
        chk(len(rows) >= 8, "slot55 行数 %s" % label)
        # 伪码字面名（次级证据：体内引用但非本表发射形状的名字）
        pc55 = bodies.get(key, "")
        lits = re.findall(r'"([A-Za-z][A-Za-z0-9_]{3,40})"', pc55)
        lits = [x for x in lits if x in fdf_names.get(fdf, set())]
        seen = []
        for x in lits:
            if x not in seen:
                seen.append(x)
        wired = {bin_.cstr(nv) for _, nv, _ in rows if nv}
        extra = [x for x in seen if x not in wired]
        A("    伪码字面名（在 FDF 且非上表）： %s" % (", ".join(extra) if extra else "（无）"))

    # ── 5. A1 tab 核心机制断言（库内 raw 复读） ──
    A("")
    A("== A2-5 Esc 族 slot3 case 表（机械抽取：case N: → FUN_xxx() 形）")
    SLOT3_TABLES = [
        ("CEscMenuMainPanel/FUN_6f39fd80", "0x6f39fd80"),
        ("CEscMenuOptionsPanel/FUN_6f39feb0", "0x6f39feb0"),
        ("CEscMenuSaveGamePanel/FUN_6f39ffe0", "0x6f39ffe0"),
    ]
    for label, key in SLOT3_TABLES:
        pc = bodies.get(key, "")
        cases = re.findall(r"case (0x[0-9a-f]+|\d+):\s*\r?\n\s*(?:uVar\d+ = )?(thunk_)?(FUN_[0-9a-f]+|FUN_\w+)\(", pc)
        pairs = []
        for c, _, fn in cases:
            cv = int(c, 0)
            pairs.append((cv, fn))
        pairs.sort()
        A("  %s： %s" % (label, ", ".join("%x→%s" % (c, f) for c, f in pairs)))
        chk(len(pairs) >= 6, "slot3 case 表 %s" % label)
    A("")
    A("== A1 三 wrapper+tab 核心+分发体（零桥复读 e116a/e116b/e64a）")
    w0 = bodies.get("0x6f296cf0", "")
    w1 = bodies.get("0x6f299420", "")
    w2 = bodies.get("0x6f298870", "")
    core = bodies.get("0x6f29cb60", "")
    disp = bodies.get("0x6f296850", "")
    chk("FUN_6f29cb60(0)" in w0.replace(" ", ""), "w0 调用核(0)")
    chk("FUN_6f29cb60(1)" in w1.replace(" ", ""), "w1 调用核(1)")
    chk("FUN_6f29cb60(2)" in w2.replace(" ", ""), "w2 调用核(2)")
    for cond, lab in [
        ("*(int *)(in_ECX + 0x16c) != param_1", "核:状态门+0x16c"),
        ("*(int *)(in_ECX + 0x16c) = param_1", "核:写+0x16c"),
        ("FUN_6f7c0f10", "核:音频踢发对1"),
        ("FUN_6f7c0c20(0)", "核:音频踢发对2"),
        ("0xfffffffe", "核:清离场旗bit0"),
        ("FUN_6f3225f0", "核:旧面板淡出tag0xf"),
        ("switch(*(undefined4 *)(in_ECX + 0x16c))", "核:面板switch"),
        ("in_ECX + 0x1fc", "核:case0面板+0x1fc"),
        ("in_ECX + 0x234", "核:case1面板+0x234"),
        ("in_ECX + 0x26c", "核:case2面板+0x26c"),
        ("FUN_6f28c790(1)", "核:入场布防"),
    ]:
        chk(cond in core, "核体缺 %r" % cond)
    A("  wrapper0/1/2→FUN_6f29cb60(0/1/2) 调用形断言 %s" % ("全过" if not [f for f in fails if "调用核" in f] else "有不过!!"))
    A("  核体 11 机制锚断言 %s" % ("全过" if not [f for f in fails if "核" in f and "调用核" not in f] else "有不过!!"))
    for cond, lab in [
        ("(**(code **)(**(int **)(in_ECX + 0x29c) + 0x10c))(1)", "分发:case0前缀 slot67(1)@+0x29c"),
        ("FUN_6f296cf0()", "分发:case0→w0"),
        ("FUN_6f299420()", "分发:case1→w1"),
        ("FUN_6f298870()", "分发:case2→w2"),
        ("FUN_6f28c790(1)", "分发:case0x12"),
        ("+ 0x1e8) + 0xd0", "分发:case0xf 旧面板隐藏"),
        ("+ 0x1e4) + 0xd4", "分发:case0x11 新面板显示"),
    ]:
        chk(cond in disp, "分发体缺 %r" % cond)
    A("  分发体 7 锚断言 %s" % ("全过" if not [f for f in fails if "分发" in f] else "有不过!!"))

    # ── 6. A2 键接线断言 ──
    A("")
    A("== A2-4 Esc 键 0x200 接线（体级常量锚）")
    KW = [
        ("0x6f39fd60", "CEscMenu slot3 单门 0x40060064", "0x40060064"),
        ("0x6f3a1d30", "MainPanel 0x40060064 支=ESC 分流", "0x200"),
        ("0x6f3a1d30", "MainPanel ESC 支第二键 0x309", "0x309"),
        ("0x6f2978b0", "Confirm slot21 双门 0x201", "0x201"),
        ("0x6f2978b0", "Confirm slot21 双门 0x200(ESC)", "0x200"),
        ("0x6f0abf80", "关闭动作回发 0x40120065", "0x40120065"),
        ("0x6f0abfc0", "确认动作回发 0x40120064", "0x40120064"),
        ("0x6f299130", "倒计时确认体 FUN_6f7c0420 拆计时", "FUN_6f7c0420"),
        ("0x6f380050", "CEscMenu ctor 按名建帧", "FUN_6f0909c0"),
        ("0x6f352800", "CGameUI 惰性带 CGameUI.cpp 锚", "CGameUI.cpp"),
        ("0x6f347e90", "MainPanel ctor 包装 PDB 锚", "CEscMenuMainPanel.h"),
        ("0x6f2a26c0", "Confirm ctor 包装 PDB 锚", "COptionsMenu.h"),
        ("0x6f09b490", "键族分发器 0x40060064 支（e162a 复读）", "0x40060064"),
        ("0x6f09b490", "键族分发器离场旗 bit0 门（e162a 复读）", "DAT_6fb662e8 & 1"),
    ]
    for addr, lab, needle in KW:
        pc = bodies.get(addr, "")
        ok = needle in pc
        A("  %-42s [%s] 含 %-18r %s" % (lab, addr, needle, "过" if ok else "不过!!"))
        chk(ok, "键接线 %s %s" % (addr, needle))

    # CEscMenu ctor 三帧树名（汇编 MOV ECX 名 VA）断言
    ctor_asm = asms.get("0x6f380050", "")
    names = []
    for l in ctor_asm.split("\n"):
        l = l.strip()
        if ": " in l:
            l = l.split(": ", 1)[1].strip()
        if l.startswith("MOV ECX, 0x"):
            va = int(l.split("0x")[1].split()[0], 16)
            names.append(va)
    A("  CEscMenu ctor MOV ECX 名 VA→串: %s" % ", ".join("%08x=%s" % (v, bin_.cstr(v)) for v in names))
    want = {"EscMenuMainPanel", "EscMenuOptionsPanel", "EscMenuSaveGamePanel"}
    gotn = {bin_.cstr(v) for v in names}
    chk(want <= gotn, "CEscMenu ctor 三帧名")
    A("  三帧树名 {EscMenuMainPanel,EscMenuOptionsPanel,EscMenuSaveGamePanel} 命中=%s" % ("过" if want <= gotn else "不过!!"))

    A("")
    A("断言失败清单：")
    if fails:
        for f in fails:
            A("  - " + f)
    else:
        A("  （空——全过）")

    # ── 7. 伪码摘录（摘要自足：消费窗不回读 raw） ──
    A("")
    A("== 伪码摘录（结论所依赖的关键体，全文见 raw）")
    EXCERPTS = [
        ("A1 wrapper（e116a）", ["0x6f296cf0", "0x6f299420", "0x6f298870"], 400),
        ("A1 tab 核心 FUN_6f29cb60（e116b）", ["0x6f29cb60"], 1600),
        ("A1 分发体 FUN_6f296850 case0/1/2 段（e64a）", ["0x6f296850"], 700),
        ("A2 CEscMenu slot3=FUN_6f39fd60（e167a）", ["0x6f39fd60"], 400),
        ("A2 MainPanel 0x40060064 支=FUN_6f3a1d30 ESC 分流（e167b）", ["0x6f3a1d30"], 900),
        ("A2 Confirm slot3=FUN_6f296830 两支（e167a）", ["0x6f296830"], 400),
        ("A2 Confirm slot21=FUN_6f2978b0 0x200/0x201 双门（e167a）", ["0x6f2978b0"], 700),
        ("A2 CDialog 确认动作 FUN_6f0abfc0 回发（e167b）", ["0x6f0abfc0"], 700),
        ("A2 倒计时确认体 FUN_6f299130（e167b）", ["0x6f299130"], 600),
        ("A2 MainPanel 状态 setter FUN_6f3b1ea0 头段（e167d）", ["0x6f3b1ea0"], 900),
    ]
    for label, keys, cap in EXCERPTS:
        for key in keys:
            pc = bodies.get(key, "")
            if not pc:
                continue
            A("-- %s [%s]" % (label, key))
            t = pc.strip()
            A("\n".join("    " + x for x in t[:cap].split("\n")))
    open(out, "w", encoding="utf-8", newline="\n").write("\n".join(lines) + "\n")
    print("\n".join(lines))
    return 0 if not fails else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]))
