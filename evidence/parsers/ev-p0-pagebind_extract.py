# ev-p0-pagebind-20261116 v1 — 扩屏九页槽55 字段绑定取证探针（零桥：raw 定点提取 + Game.dll PE 直读
# + 本地 MPQ 生效链 FDF 帧树 + events.rs 交叉对表 + 断言）
# 任务（ev-p0-pagebind 窗，matrix §2c.3 A2「扩屏九屏槽55 字段域」取证刀）：
#   屏枚举 5/6/7/8/9/11/13/14 八屏槽55 体逐字段「名字→事件 id→this 字段偏移→FDF 帧」绑定表
#   （12 ScoreScreen=E-0166 已闭，仅核对真入口不重证）；主表 vtable+0xdc 真入口 9/9 零桥核对；
#   生效 FDF（E-0130 链 8>3>1>0）帧声明对照与资源覆盖来源；跨屏共享帧名/助手分族；
#   初始化/注册事件/默认值/共享助手四分域区分。
# 输入 raw（subject 逐份钉 Game.dll sha256 e04d1716…7b09d0c3a）：
#   out-20261116152158-ev-p0-pagebind-a-asm-o5cu.json（14 调用：八屏槽55 汇编+三助手伪码/汇编）
#   out-20261116152205-ev-p0-pagebind-b-helpers-4bak.json（30 调用：绑定路径 helper 伪码）
#   out-20261110134412-e64a-overrides-nrdw.json（E-0064 复用：八屏槽55 伪码）
#   out-20261110135412-e70b-helpers-7x1o.json（E-0070 复用：屏助手族 5 体）
# 用法: python -X utf8 ev-p0-pagebind_extract.py <安装根目录> <输出摘要.txt>
import hashlib
import json
import os
import re
import struct
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import probe_e0166_bind55 as e166
from probe_e0166_bind55 import EFF_CHAIN, GAME_DLL_SHA256, Mpq, scan_frames, strip_block_comments

RAW_DIR = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "raw")
RAW = {
    "a": "out-20261116152158-ev-p0-pagebind-a-asm-o5cu.json",
    "b": "out-20261116152205-ev-p0-pagebind-b-helpers-4bak.json",
    "c": "out-20261116152808-ev-p0-pagebind-c-helper-audio-tg3v.json",
    "e64a": "out-20261110134412-e64a-overrides-nrdw.json",
    "e70b": "out-20261110135412-e70b-helpers-7x1o.json",
}

# 九屏登记（类/主 vtable/槽55 VA/生效 FDF 名/屏按钮助手/槽55 基址寄存器）。
# vtable+0xdc=槽55（57 槽主表，零桥核对）；助手=FUN_6f09ef40 查名+FUN_6f7c0920 音频挂接+FUN_6f0bf020 注册的屏薄包装。
SCREENS = [
    # (idx, 屏名, 类, vtable_va, slot55_va, fdf, helper_va, base_reg)
    (5, "Skirmish", "CSkirmish", 0x6F9843A4, 0x6F2BFCd0, "UI\\FrameDef\\Glue\\Skirmish.fdf", 0x6F2C3900, "ESI"),
    (6, "CustomCampaignMenu", "CCustomCampaignMenu", 0x6F9840D4, 0x6F2BCA60, "UI\\FrameDef\\Glue\\CustomCampaignMenu.fdf", 0x6F2C36C0, "ESI"),
    (7, "CampaignMenu", "CCampaignMenu", 0x6F982CA0, 0x6F2BC760, "UI\\FrameDef\\Glue\\CampaignMenu.fdf", 0x6F2C3680, "EDI"),
    (8, "LocalMultiplayerJoin", "CLocalMultiplayerJoin", 0x6F98450C, 0x6F2BDD90, "UI\\FrameDef\\Glue\\LocalMultiplayerJoin.fdf", 0x6F2C37C0, "EDI"),
    (9, "LocalMultiplayerCreate", "CLocalMultiplayerCreate", 0x6F984674, 0x6F2BDA90, "UI\\FrameDef\\Glue\\LocalMultiplayerCreate.fdf", 0x6F2C3780, "ESI"),
    (11, "GameChatroom", "CGameChatroom", 0x6F982F7C, 0x6F2BCD60, "UI\\FrameDef\\Glue\\GameChatroom.fdf", 0x6F2C3700, "EDI"),
    (12, "ScoreScreenFrame", "CScoreScreen", 0x6F984AAC, 0x6F2BED30, "UI\\FrameDef\\Glue\\ScoreScreen.fdf", None, None),  # E-0166 已闭
    (13, "ViewReplayScreen", "CViewReplayScreen", 0x6F983F58, 0x6F2BFFD0, "UI\\FrameDef\\Glue\\ViewReplayScreen.fdf", 0x6F2C3940, "ESI"),
    (14, "LoadSavedGameScreen", "CLoadSavedGameScreen", 0x6F98423C, 0x6F2BD290, "UI\\FrameDef\\Glue\\LoadSavedGameScreen.fdf", 0x6F2C3740, "ESI"),
]
HELPER_FAMILY = {0x6F2C3590, 0x6F2C3680, 0x6F2C36C0, 0x6F2C3700, 0x6F2C3740, 0x6F2C3780,
                 0x6F2C37C0, 0x6F2C3840, 0x6F2C38C0, 0x6F2C3900, 0x6F2C3940}
SUBSCREEN_FACTORY = 0x6F0909C0   # (0,0,0) 子屏递归工厂（E-0059/E-0064）
AUDIO_ATTACH = 0x6F7C0920         # CControlSet 集加挂（E-0163③ 定案 CONTROL_SET_ADD）
ANCHOR_ASM = 0x6F0BD750          # 锚点对装配（E-0070）
EVENT_REG_A = 0x6F29AA70          # 注册对族（E-0070/E-0101）
EVENT_REG_B = 0x6F29A980

INSTALL_HINT = os.path.join("testdata", "WarcraftIIIFrozenThrone")


def load_results(tag):
    with open(os.path.join(RAW_DIR, RAW[tag]), "rb") as fh:
        d = json.load(fh)
    out = []
    for r in d["results"]:
        j = json.loads(r["result"]["content"][0]["text"])
        out.append((r["call"], j))
    return out


class Pe:
    def __init__(self, path):
        self.data = open(path, "rb").read()
        e = struct.unpack_from("<I", self.data, 0x3C)[0]
        nsec = struct.unpack_from("<H", self.data, e + 6)[0]
        opt = struct.unpack_from("<H", self.data, e + 20)[0]
        self.base = struct.unpack_from("<I", self.data, e + 24 + 28)[0]
        so = e + 24 + opt
        self.secs = []
        for i in range(nsec):
            o = so + i * 40
            nm = self.data[o:o + 8].rstrip(b"\0").decode("ascii")
            vs, va, rs, ra = struct.unpack_from("<IIII", self.data, o + 8)
            self.secs.append((nm, va, vs, ra, rs))

    def va_off(self, va):
        rva = va - self.base
        for nm, vaddr, vsize, ra, rsize in self.secs:
            if vaddr <= rva < vaddr + max(vsize, rsize) and rva - vaddr < rsize:
                return ra + (rva - vaddr)
        return None

    def u32(self, va):
        o = self.va_off(va)
        assert o is not None, "va %#x unmapped" % va
        return struct.unpack_from("<I", self.data, o)[0]

    def cstr(self, va):
        o = self.va_off(va)
        if o is None:
            return None
        return self.data[o:o + 96].split(b"\0")[0].decode("ascii", "replace")


INS_RE = re.compile(r"^(0x[0-9a-f]+): (.*)$")


def parse_ins(asm_text):
    out = []
    for line in asm_text.splitlines():
        m = INS_RE.match(line.strip())
        if m:
            out.append((int(m.group(1), 16), m.group(2).strip()))
    return out


def push_imms_before(ins, i):
    """从第 i 条 CALL 向上收连续 PUSH imm（遇上一条 CALL/RET 止），返回逆序恢复后的实参序。"""
    args = []
    j = i - 1
    while j >= 0 and len(args) < 4:
        t = ins[j][1]
        if t.startswith("CALL") or t.startswith("RET"):
            break
        m = re.match(r"^PUSH (0x[0-9a-f]+|\d+)$", t)
        if m:
            args.append(m.group(1))
        j -= 1
    return list(reversed(args))  # 最后 PUSH 的先弹出=第一实参；列表= PUSH 序（逆序读）


def extract_screen_bindings(asm_text, helper_va, base_reg):
    """槽55 体绑定行提取：helper 行（名,id,字段）+ 裸查行（名,消费）+ 子屏工厂/音频挂接/注册对/旗标。"""
    ins = parse_ins(asm_text)
    rows = []          # 有序绑定行
    events = []        # 直接注册对
    flags = []         # OR 旗标写站
    audio_hosts = []   # FUN_6f7c0920 挂接宿主字段
    subscreens = []    # FUN_6f0909c0(0,0,0) → 字段
    for i, (va, t) in enumerate(ins):
        m = re.match(r"^CALL (0x[0-9a-f]+)$", t)
        if not m:
            continue
        tgt = int(m.group(1), 16)
        if tgt == 0x6F09EF40:
            # 裸查：窗口内上溯 MOV ECX, imm（允许中间夹对前一结果的内联写）
            name_va = None
            for j in range(i - 1, max(i - 6, -1), -1):
                mm = re.match(r"^MOV ECX, (0x6f9[0-9a-f]+)$", ins[j][1])
                if mm:
                    name_va = int(mm.group(1), 16)
                    break
                if ins[j][1].startswith("CALL"):
                    break
            # 消费：窗口内下找 EAX 的第一个去向（宽窗 14 条；bd750 锚点装配带宿主字段；
            # 引用计数形=MOV R32,EAX 后经 R32 写字段；音频挂接实参形=PUSH EAX+LEA ECX,[base+off]）
            consumer = None
            host = None
            tmp_reg = None
            for j in range(i + 1, min(i + 14, len(ins))):
                tt = ins[j][1]
                if tt.startswith("CALL"):
                    mm = re.match(r"^CALL (0x[0-9a-f]+)$", tt)
                    if mm and int(mm.group(1), 16) == ANCHOR_ASM:
                        consumer = "temp 锚点装配 FUN_6f0bd750(帧+0xb4,1)→宿主 this%s" % (host or "?")
                    elif mm and int(mm.group(1), 16) == AUDIO_ATTACH and consumer == "audio-arg":
                        consumer = "音频挂接实参（宿主 this%s）" % (host or "?")
                    elif mm and consumer == "audio-arg":
                        consumer = "PUSH EAX → FUN_%x 实参" % int(mm.group(1), 16)
                    break
                ms = re.match(r"^MOV dword ptr \[%s \+ (0x[0-9a-f]+)\], (EAX|ESI|EDI|EBX|EBP)$" % base_reg, tt)
                if ms:
                    consumer = "+%s" % ms.group(1)
                    break
                mf = re.match(r"^MOV dword ptr \[EAX \+ (0x[0-9a-f]+)\], (0x[0-9a-f]+|\d+)$", tt)
                if mf:
                    consumer = "帧内写 [帧+%s]=%s" % (mf.group(1), mf.group(2))
                    break
                mh = re.match(r"^MOV ECX, dword ptr \[%s \+ (0x[0-9a-f]+)\]$" % base_reg, tt)
                if mh:
                    host = "+%s" % mh.group(1)
                if tt == "PUSH EAX":
                    consumer = "audio-arg"   # 候选：待 CALL 6f7c0920 判定
                    continue
                ml = re.match(r"^LEA ECX, \[%s \+ (0x[0-9a-f]+)\]$" % base_reg, tt)
                if ml:
                    host = "+%s" % ml.group(1)
                    continue
                mt = re.match(r"^MOV (ESI|EDI|EBX|EBP), EAX$", tt)
                if mt:
                    tmp_reg = mt.group(1)
            if consumer == "audio-arg":
                consumer = "音频挂接实参（宿主 this%s）" % (host or "?")
            elif consumer is None and tmp_reg:
                consumer = "temp 寄存器暂存（%s，跨调用消费）" % tmp_reg
            rows.append(("bare", name_va, consumer, va))
        elif tgt == helper_va:
            args = push_imms_before(ins, i)
            # helper 为 stdcall RET 8：PUSH id；PUSH 名（PUSH 序末两位=[id,名]? 实参序=名,id）
            name_va = None
            ev_id = None
            for a in args:
                if a.startswith("0x6f9"):
                    name_va = int(a, 16)
                elif a not in ("0",) and re.match(r"^(0x[0-9a-f]+|\d+)$", a):
                    ev_id = a
            consumer = None
            for j in range(i + 1, min(i + 8, len(ins))):
                tt = ins[j][1]
                if tt.startswith("CALL"):
                    break
                ms = re.match(r"^MOV dword ptr \[%s \+ (0x[0-9a-f]+)\], EAX$" % base_reg, tt)
                if ms:
                    consumer = "+%s" % ms.group(1)
                    break
            rows.append(("helper", name_va, (ev_id, consumer), va))
        elif tgt == SUBSCREEN_FACTORY:
            consumer = None
            for j in range(i + 1, min(i + 8, len(ins))):
                tt = ins[j][1]
                if tt.startswith("CALL"):
                    break
                ms = re.match(r"^MOV dword ptr \[%s \+ (0x[0-9a-f]+)\], EAX$" % base_reg, tt)
                if ms:
                    consumer = "+%s" % ms.group(1)
                    break
            subscreens.append((consumer, va))
        elif tgt == AUDIO_ATTACH:
            # 宿主：调用前 LEA ECX,[base+off] / MOV ECX,dword ptr [base+off]
            host = None
            for j in range(i - 1, max(i - 6, -1), -1):
                tt = ins[j][1]
                ml = re.match(r"^(?:LEA ECX, \[%s \+ (0x[0-9a-f]+)\]|MOV ECX, dword ptr \[%s \+ (0x[0-9a-f]+)\])$" % (base_reg, base_reg), tt)
                if ml:
                    host = "+%s" % (ml.group(1) or ml.group(2))
                    break
                if tt.startswith("CALL"):
                    break
            audio_hosts.append((host, va))
        elif tgt in (EVENT_REG_A, EVENT_REG_B):
            args = push_imms_before(ins, i)
            events.append(("FUN_%x" % tgt, args, va))
        else:
            mo = re.match(r"^OR dword ptr \[%s \+ (0x[0-9a-f]+)\], (0x[0-9a-f]+|\d+)$" % base_reg, t)
            if mo:
                flags.append(("+%s" % mo.group(1), mo.group(2), va))
    return rows, events, flags, audio_hosts, subscreens


def read_effective_ex(install_root, name, tables):
    """E-0130 生效链按名读取（e0166 同源；返回 (archive, bytes) 或 None）。"""
    for arch in EFF_CHAIN:
        m = Mpq(os.path.join(install_root, arch))
        if m.find(name) is not None:
            a, b = e166.read_effective(install_root, name, tables)
            return a, b
    return None, None


def read_from_archive(install_root, arch, name, tables):
    """指定单档按名读取（不走生效链；e166.read_effective 的单档钉定变体）。"""
    m = Mpq(os.path.join(install_root, arch))
    bi = m.find(name)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", m.bb, bi * 16)
    n = (d8 + m.sector - 1) // m.sector
    key = m.c.hash_string(os.path.basename(name).encode("ascii"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    m.f.seek(off)
    raw = bytearray(m.f.read(d4))
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        m.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    out = bytearray()
    import zlib as _z
    import probe_e22c_explode as _ex
    for k in range(n):
        data = bytearray(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            m.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = m.sector if k != n - 1 else (d8 & (m.sector - 1) or m.sector)
        if len(data) == real:
            out += data
            continue
        if data[0] == 0x02:
            out += _z.decompress(bytes(data[1:]))
        elif data[0] == 0x08:
            d = _ex.Explode(tables, bytes(data[1:]))
            d.buf = data[3]
            d.avail = 0
            out += d.decode()
        else:
            raise AssertionError("压缩标记 %#x 未支持（%s @%s）" % (data[0], name, arch))
    if len(out) != d8:
        raise AssertionError("%s @%s 展开长度 %d != %d" % (name, arch, len(out), d8))
    return bytes(out)


def read_base(install_root, name):
    try:
        return read_from_archive(install_root, "war3.mpq", name,
                                 e166.explode_tables())
    except AssertionError:
        return None


EVENTS_RS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..",
                         "crates", "war3", "src", "glue", "events.rs")


def parse_events_rs():
    """读 events.rs SCREEN_EVENTS 的 named 注册（屏 idx → [(名, id)]，单一只读源交叉）。"""
    src = open(EVENTS_RS, encoding="utf-8").read()
    i = src.index("SCREEN_EVENTS")
    j = src.index("SCREEN_SLOT3_CASES")
    blk = src[i:j]
    out = {}
    for m in re.finditer(r"ScreenEvents\s*\{([^}]+)\}", blk, re.S):
        b = m.group(1)
        idx = re.search(r"index:\s*(\d+)", b)
        if not idx:
            continue
        k = int(idx.group(1))
        rows = re.findall(r'named\("([^"]+)",\s*(0x[0-9a-f]+|\d+)\)', b)
        out[k] = [(n, int(v, 0)) for n, v in rows]
    return out


def main(install_root, out_txt):
    L = []
    asserts = []

    def A(cond, label):
        asserts.append((bool(cond), label))
        if not cond:
            L.append("# FAIL %s" % label)

    def W(s=""):
        L.append(s)

    # ── 身份 ──
    dll_path = os.path.join(install_root, "Game.dll")
    dll_sha = hashlib.sha256(open(dll_path, "rb").read()).hexdigest()
    A(dll_sha == GAME_DLL_SHA256, "Game.dll sha256=e04d1716…（%s）" % dll_sha[:16])
    pe = Pe(dll_path)

    R = {t: load_results(t) for t in RAW}

    def subj_pin(tag):
        for call, j in R[tag]:
            A(j["subject"]["digest"]["sha256"] == GAME_DLL_SHA256,
              "%s %s subject 钉 Game.dll" % (tag, call.get("args", {}).get("procedure")))

    subj_pin("a"); subj_pin("b"); subj_pin("c"); subj_pin("e64a"); subj_pin("e70b")

    def pick(tag, tool, proc):
        for call, j in R[tag]:
            if call.get("tool") == tool and call.get("args", {}).get("procedure") == proc:
                return j["normalized_result"]
        return None

    # ── 主表真入口核对（九屏 vtable+0xdc） ──
    W("# ev-p0-pagebind 扩屏九页槽55 字段绑定（零桥提取；断言清单见文末）")
    W("Game.dll sha256=%s" % dll_sha)
    W()
    W("== ① 主表真入口（57 槽主 vtable+0xdc 零桥直读；12 SS=E-0166 已闭仅核对） ==")
    for idx, nm, cls, vt, s55, fdf, hv, br in SCREENS:
        got = pe.u32(vt + 0xDC)
        A(got == s55, "屏%d %s 主表+0xdc=%#x==FDF_LOADS 槽55" % (idx, cls, s55))
        W("  屏%-2d %-24s vt=%#x +0xdc→%#x %s" % (idx, cls, vt, got, "OK" if got == s55 else "MISMATCH"))

    # ── 八屏绑定行提取 ──
    tables = e166.explode_tables()
    evrs = parse_events_rs()
    shared = {}   # 名字串 VA → [(屏, 用途)]
    screen_out = {}
    for idx, nm, cls, vt, s55, fdf, hv, br in SCREENS:
        if idx == 12:
            continue
        asm = pick("a", "procedure_assembly", "0x%x" % s55)
        A(asm is not None, "屏%d 槽55 汇编在档" % idx)
        rows, events, flags, audio_hosts, subscreens = extract_screen_bindings(asm, hv, br)
        # 伪码裸查计数对合（e64a）
        pseudo = None
        for call, j in R["e64a"]:
            if call.get("args", {}).get("procedure", "").lower().endswith("%x" % s55):
                pseudo = j["normalized_result"]
        bare_n = sum(1 for r in rows if r[0] == "bare")
        A(pseudo is not None and pseudo.count("FUN_6f09ef40()") == bare_n,
          "屏%d 汇编裸查 %d==伪码裸查 %d" % (idx, bare_n, pseudo.count("FUN_6f09ef40()") if pseudo else -1))
        helper_rows = [r for r in rows if r[0] == "helper"]
        # events.rs 交叉（named 注册 = helper (名,id) 集）
        got_pairs = []
        for kind, name_va, payload, va in helper_rows:
            nm_ = pe.cstr(name_va) if name_va else None
            ev = payload[0]
            got_pairs.append((nm_, int(ev, 0) if ev is not None else None))
        exp = sorted(evrs.get(idx, []))
        got_sorted = sorted([(n, e) for n, e in got_pairs if n and e is not None])
        A(got_sorted == exp, "屏%d helper(名,id)=%d 对==events.rs named 集" % (idx, len(exp)))
        # 助手音频挂接宿主偏移必须从汇编恢复（八体齐 a/c 档）
        hoff = helper_audio_off(hv)
        A(hoff is not None, "屏%d 助手 FUN_%x 音频挂接宿主偏移在档" % (idx, hv))
        # 裸查消费必须全归类（字段/锚点临时/帧内写），无 None
        unacc = [r for r in rows if r[0] == "bare" and r[2] is None]
        A(not unacc, "屏%d 裸查消费全归类（未归类 %d）" % (idx, len(unacc)))
        screen_out[idx] = dict(rows=rows, events=events, flags=flags,
                               audio_hosts=audio_hosts, subscreens=subscreens,
                               name=nm, cls=cls, fdf=fdf, base=br, slot55=s55)
        for kind, name_va, payload, va in rows:
            nm_ = pe.cstr(name_va) if name_va else "?%s" % (("%x" % name_va) if name_va else "NONE")
            shared.setdefault(nm_, []).append(idx)

    # ── 输出八屏逐屏绑定表 ──
    W()
    W("== ② 八屏槽55 逐字段绑定表（序=汇编序；helper=查名+注册+音频挂接薄包装；bare=裸查名） ==")
    for idx, nm, cls, vt, s55, fdf, hv, br in SCREENS:
        if idx == 12:
            continue
        so = screen_out[idx]
        W()
        W("-- 屏%d %s／%s 槽55=%#x 基址寄存器 %s --" % (idx, nm, cls, s55, br))
        W("   helper=FUN_%x(名,id)〔查名 FUN_6f09ef40→音频挂接 FUN_6f7c0920(this+%#x)→注册 FUN_6f0bf020(id,this,1)→返帧〕"
          % (hv, helper_audio_off(hv) if (helper_audio_off(hv) or 0) else 0))
        for kind, name_va, payload, va in so["rows"]:
            nm_ = pe.cstr(name_va) if name_va else "?%s" % (("%x" % name_va) if name_va else "NONE")
            if kind == "helper":
                ev, consumer = payload
                W("   [helper] %-28s id=%-4s → this%s" % (nm_, ev, consumer))
            else:
                W("   [bare]   %-28s @%#010x → %s" % (nm_, name_va or 0, payload))
        for c, va in so["subscreens"]:
            W("   [subscreen] FUN_6f0909c0(0,0,0) → this%s" % c)
        if so["flags"]:
            W("   旗标写站: " + "; ".join("%s|=%s" % (f[0], f[1]) for f in so["flags"]))
        if so["events"]:
            W("   直接注册对: " + "; ".join(
                "%s(id=%s,this,1)" % (e[0], e[1][-1] if e[1] else "?") for e in so["events"]))
        if so["audio_hosts"]:
            W("   音频挂接宿主: " + "; ".join("this%s" % h[0] for h in so["audio_hosts"]))

    # ── 生效 FDF 对照 ──
    W()
    W("== ③ 生效 FDF 对照（E-0130 链 8>3>1>0；帧声明=Frame \"TYPE\" \"NAME\" 逐深度） ==")
    for idx, nm, cls, vt, s55, fdf, hv, br in SCREENS:
        if idx == 12:
            continue
        so = screen_out[idx]
        eff_arch, eff_bytes = read_effective_ex(install_root, fdf, tables)
        A(eff_bytes is not None, "屏%d 生效档 %s 在链命中（%s）" % (idx, fdf, eff_arch))
        base_bytes = read_base(install_root, fdf)
        text = strip_block_comments(eff_bytes.decode("utf-8", "replace"))
        decls, balanced = scan_frames(re.sub(r"\r", "", text))
        A(balanced, "屏%d 生效档花括号平衡" % idx)
        decl_map = {}
        for depth, ftype, fname_, lineno in decls:
            decl_map.setdefault(fname_, []).append((depth, ftype))
        # 逐档在档清单（资源覆盖来源全景）
        per_arch = []
        for arch in EFF_CHAIN:
            try:
                b = read_from_archive(install_root, arch, fdf, tables)
            except AssertionError:
                b = None
            if b is not None:
                per_arch.append("%s=%dB sha=%s" % (arch, len(b),
                                                   hashlib.sha256(b).hexdigest()[:12]))
        same_as_base = base_bytes is not None and base_bytes == eff_bytes
        W()
        W("-- 屏%d %s 生效档=%s %dB sha256=%s 声明 %d 帧；基档 %s；逐档：%s --"
          % (idx, fdf.split("\\")[-1], eff_arch, len(eff_bytes),
             hashlib.sha256(eff_bytes).hexdigest()[:16], len(decls),
             ("内容与生效档逐字节一致" if same_as_base else
              ("%dB sha=%s ≠ 生效档" % (len(base_bytes), hashlib.sha256(base_bytes).hexdigest()[:12])) if base_bytes else "无此档（生效档为唯一来源）"),
             " | ".join(per_arch) if per_arch else "链零命中"))
        # 绑定名对照
        miss = []
        for kind, name_va, payload, va in so["rows"]:
            nm_ = pe.cstr(name_va) if name_va else None
            if nm_ is None:
                continue
            if nm_ in decl_map:
                d = decl_map[nm_][0]
                W("   %-28s ∈ FDF %s depth%d" % (nm_, d[1], d[0]))
            else:
                miss.append(nm_)
                W("   %-28s ∉ 本屏 FDF 声明" % nm_)
        so["fdf_miss"] = miss
        so["decl_count"] = len(decls)
        so["eff_arch"] = eff_arch
        so["eff_sha"] = hashlib.sha256(eff_bytes).hexdigest()
        so["eff_size"] = len(eff_bytes)

    # ── 八屏初始化顺序与尾步（伪码调用序；四分域之初始化/默认值面） ──
    W()
    W("== ⑤ 初始化顺序与尾步（e64a 伪码调用序；helper/bare=绑定、注册对=事件、尾步=初始化/默认值） ==")
    for idx, nm, cls, vt, s55, fdf, hv, br in SCREENS:
        if idx == 12:
            continue
        pseudo = None
        for call, j in R["e64a"]:
            if call.get("args", {}).get("procedure", "").lower().endswith("%x" % s55):
                pseudo = j["normalized_result"]
        seq = re.findall(r'(FUN_[0-9a-f]+|Ordinal_\d+)\(([^)]*)\)', pseudo)
        seen = []
        for fn, args in seq:
            a = args.strip()
            if fn in ("FUN_6f09ef40", "FUN_%x" % s55):
                continue
            key = (fn, a)
            if key not in seen:
                seen.append(key)
        W("-- 屏%d %s --" % (idx, nm))
        W("   " + "; ".join("%s(%s)" % (f, a) for f, a in seen))

    # ── job B 绑定路径 helper 语义分族（手写分类 + 体内 token 断言锁定） ──
    HELPER_SEM = [
        # (VA, 分族, 必含 token)
        ("0x6f29e5b0", "文件列表屏共享后置步（this+0x658=列表 id；0x104 串装载→this+0x348；空串 intern→this+0x44c；复位 +0x550/+0x23c/+0x210/+0x214=1；CC/VR/LS 三屏共用）", "0x658"),
        ("0x6f2a16f0", "版本化偏好目录装载（this+0x65c=id 门；<0x4f=79 项偏好域；FUN_6f023e00/60 读串→FUN_6f29ba20 装载；Skirmish 用版本+0x42/LMCreate 版本+0x44）", "0x4f"),
        ("0x6f2b4730", "Skirmish 七对帧 vt+0x10c 使能开关（+0x168/+0x184 … +0x180/+0x19c 七对；域外字段族）", "switch"),
        ("0x6f0b3af0", "CPopupMenu 项选择内层（this+0x1ec 弹出宿主/+0x1f0 选择位；0x100 门+Set 双发 FUN_6f0b2470/6f0aa130）", "0x1f0"),
        ("0x6f0b41a0", "CPopupMenu 选择写方（断言锚 CPopupMenu.cpp:0xaf；-1→空串；FUN_6f0b32f0 取项）", "CPopupMenu.cpp"),
        ("0x6f0bd7c0", "单字段 setter（this+0x5c）+FUN_6f0bd630 脏通知（E-0070 锚装配族第四体）", "0x5c"),
        ("0x6f30d6f0", "Campaign 尾步（全局对象 +0x10→+8→+0x2288 写 0x4e4f4e45='NONE'+0x228c=0）", "0x4e4f4e45"),
        ("0x6f30f560", "全局装载就绪位读方（+0x10→+8→+0x610；E-0125 CLoading 面/Chatroom 共用）", "0x610"),
        ("0x6f2e1400", "GameChatroom TeamSetup 编排（FUN_6f2820b0==4 对局型门→FUN_6f2e4d20；失败支弹窗 0x200+FUN_6f29e8f0 回退族）", "6f2820b0"),
        ("0x6f2e1af0", "GameChatroom 聊天态刷新（FUN_6f30eda0×3/ee00 段+0x424e4554 fourCC 分支）", "0x424e4554"),
        ("0x6f282140", "聊天域单例门（DAT_6fbe5358；+0x348 环 0x29 步进；FUN_6f30f560/da70/283400 链）", "6fbe5358"),
        ("0x6f283400", "bool 门（FUN_6f842750+域字节 +0x31/+0x54/+0x8a）", "0x31"),
        ("0x6f28c6d0", "单字段 setter（this+0x188）", "0x188"),
        ("0x6f295bc0", "单字段 setter（this+0x18c）", "0x18c"),
        ("0x6f29a520", "聊天行构造（FUN_6f2821e0/282b30/287280/282df0 域）", "6f282b30"),
        ("0x6f2a1f40", "偏好 0x4e 串→FUN_6f324ad0 版本化资产查找（Chatroom 名牌面）", "0x4e"),
        ("0x6f2a2540", "聊天文本格式化（512×2 栈缓冲+FUN_6f0cf0a0 消费链）", "512"),
        ("0x6f2af9d0", "弹窗 0x200 +FUN_6f2a1ba0/0x12 默认行（Chatroom 失败面）", "0x200"),
        ("0x6f2b0650", "Chatroom 状态机（FUN_6f281910 值 0x2c/0x33..0x37 switch+FUN_6f29e8f0 回退族）", "0x2c"),
        ("0x6f17fb90", "文本度量四参与（FUN_6f78a220 相对单位+FUN_6f0cf0a0）", "6f78a220"),
        ("0x6f02a2f0", "浮点标度读（FUN_6f021fb0/022250/022010 链）", "6f022250"),
        ("0x6f0999b0", "帧标度链查（+0x30 自身→+0x20 父链→FUN_6f175f00 兜底）", "0x30"),
        ("0x6f0999d0", "帧标度求值（+0x34 float→FUN_6f17fb40/父链递归）", "0x34"),
        ("0x6f0a99e0", "CTextFrame intern 串读（+0x1e8/+0x1ec 双槽=E-0166 SetText 写站对；Ordinal_501 拷出）", "0x1ec"),
        ("0x6f0bd6b0", "列表 flush 环（DAT_6fb66420>0→FUN_6f0bd280 步进）", "6fb66420"),
        ("0x6f0be300", "位或写（this+0x1cc|=this+0x1d0→vt+0xf4 通知=E-0169 位族）", "0xf4"),
        ("0x6f023e00", "CPreferencesWar3 单例确保（断言串 CPreferencesWar3.cpp:0xe1）", "CPreferencesWar3.cpp"),
        ("0x6f023e60", "偏好串读（id≤0x4e；+0x1c/+0x24 桶=E-0161 TSHashTable）", "0x4e"),
        ("0x6f023ed0", "偏好读（id≤0x4e；+0x44/+0x4c 第二表）", "0x4e"),
        ("0x6f840df0", "虚调 vt+0x5c（FUN_6f04efb0 对象域；缺省 5）", "0x5c"),
    ]
    W()
    W("== ⑥ 绑定路径 helper 语义分族（job B 伪码；token 断言锁定） ==")
    for va, sem, tok in HELPER_SEM:
        pc = pick("b", "procedure_pseudo_code", va)
        A(pc is not None and tok in pc, "helper %s 体含锚 %s" % (va, tok))
        W("   FUN_%s  %s" % (va[2:], sem))

    # ── 跨屏共享帧名/共享名字串 VA ──
    W()
    W("== ④ 跨屏共享（同名绑定 ≥2 屏）与独占名 ==")
    for nm_, idxs in sorted(shared.items()):
        if len(idxs) >= 2:
            W("   %-28s ×%d 屏 %s" % (nm_, len(idxs), sorted(set(idxs))))

    # ── 断言报告 ──
    W()
    W("== 断言（%d 项） ==" % len(asserts))
    ok = sum(1 for c, _ in asserts if c)
    for c, label in asserts:
        W("  [%s] %s" % ("ok" if c else "FAIL", label))
    W("断言 %d/%d 通过" % (ok, len(asserts)))
    blob = "\n".join(L) + "\n"
    with open(out_txt, "w", encoding="utf-8", newline="\n") as fh:
        fh.write(blob)
    print("wrote %s (%d lines, asserts %d/%d, sha256=%s)"
          % (out_txt, len(L), ok, len(asserts), hashlib.sha256(blob.encode()).hexdigest()))


_helper_audio_cache = {}


def helper_audio_off(hv):
    """屏助手音频挂接宿主偏移：a/c 档（本刀）汇编 LEA ECX,[ESI+off]。八屏助手全集本刀已齐汇编。"""
    if hv in _helper_audio_cache:
        return _helper_audio_cache[hv]
    off = None
    for tag in ("a", "c", "e70b"):
        for call, j in R_G.get(tag, []):
            if call.get("tool") == "procedure_assembly" and call.get("args", {}).get("procedure") == "0x%x" % hv:
                m = re.search(r"LEA ECX, \[ESI \+ (0x[0-9a-f]+)\]", j["normalized_result"])
                if m:
                    off = int(m.group(1), 16)
                break
    _helper_audio_cache[hv] = off
    return off


R_G = {}

if __name__ == "__main__":
    root = sys.argv[1] if len(sys.argv) > 1 else INSTALL_HINT
    out = sys.argv[2] if len(sys.argv) > 2 else "ev-p0-pagebind-summary.txt"
    R_G["a"] = load_results("a")
    R_G["c"] = load_results("c")
    R_G["e70b"] = load_results("e70b")
    main(root, out)
