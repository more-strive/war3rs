# -*- coding: utf-8 -*-
# ev-p2-initbase_scripts.py — E-0243 前置只读语料解析（零桥，纯原版文件读）
# 目的：生效覆盖序抽 scripts\common.j / scripts\blizzard.j；war3.mpq (2)BootyBay.w3m
#       内嵌 MPQ@0x200（E-0212 事实C）抽 war3map.j；机械建立 main() 调用闭包，
#       定位停点 SetPlayerAlliance（Y 刀 e2e 终点）之后的 native 序列（InitBlizzard 带证据面）。
# 复用：probe_e0006_decrypt.Crypt + probe_e0229_doo_corpus 的 HM3W/嵌套语义（E-0006/0007/0043/0212 镜像）；
#       扇区读=parallel-ev-damage-20261116_commonj.py 自适应偏移表双形态。
# 用法: python -I ev-p2-initbase_scripts.py <安装目录> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, os, re, struct, sys, tempfile, zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0006_decrypt import Crypt

FREE = 0xFFFFFFFF
DELETED = 0xFFFFFFFE
FLAG_IMPLODE = 0x100
FLAG_COMPRESS = 0x200
FLAG_ENCRYPTED = 0x10000
FLAG_FIX_KEY = 0x20000
FLAG_SINGLE_UNIT = 0x1000000
FLAG_EXISTS = 0x80000000

CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]


class Arch:
    """E-0006/E-0007/E-0043 语义：v0 头+双表解密+扇区族/单块单元读取（自适应偏移表双形态）。"""

    def __init__(self, path, base=0):
        self.f = open(path, "rb")
        self.base = base
        self.f.seek(base)
        head = self.f.read(32)
        assert head[:4] == b"MPQ\x1a", path
        shift = struct.unpack_from("<H", head, 14)[0]
        hash_pos, block_pos = struct.unpack_from("<II", head, 16)
        hash_size, block_count = struct.unpack_from("<II", head, 24)
        self.crypt = Crypt()
        self.hash_table = self._table(base + hash_pos, hash_size * 16,
                                      self.crypt.hash_string(b"(hash table)", 3))
        self.block_table = self._table(base + block_pos, block_count * 16,
                                       self.crypt.hash_string(b"(block table)", 3))
        self.hash_size = hash_size
        self.sector = 0x200 << (shift & 0x1F)

    def _table(self, off, size, key):
        self.f.seek(off)
        buf = bytearray(self.f.read(size))
        self.crypt.decrypt(buf, key)
        return [struct.unpack_from("<IIII", buf, i * 16) for i in range(len(buf) // 16)]

    def find(self, name):
        c = self.crypt
        n1 = c.hash_string(name, 1)
        n2 = c.hash_string(name, 2)
        mask = self.hash_size - 1
        idx = c.hash_string(name, 0) & mask
        start = idx
        while True:
            e1, e2, lp, bi = self.hash_table[idx]
            if bi == FREE:
                return None
            if bi != DELETED and e1 == n1 and e2 == n2:
                return bi
            idx = (idx + 1) & mask
            if idx == start:
                return None

    def read(self, name):
        bi = self.find(name)
        if bi is None:
            return None
        pos, csize, fsize, flags = self.block_table[bi]
        if not (flags & FLAG_EXISTS):
            return None
        self.f.seek(self.base + pos)
        raw = self.f.read(csize)
        base = name[name.rfind(b"\\") + 1:] if b"\\" in name else name
        key = self.crypt.hash_string(base, 3)
        if not (flags & (FLAG_IMPLODE | FLAG_COMPRESS)) and not (flags & FLAG_ENCRYPTED):
            return raw[:fsize]
        if flags & FLAG_SINGLE_UNIT:
            data = bytearray(raw)
            if flags & FLAG_ENCRYPTED:
                self.crypt.decrypt(data, key)
            return bytes(data)[:fsize]
        n = (fsize + self.sector - 1) // self.sector
        tbl = 4 * (n + 1)
        hdr_plain = struct.unpack_from("<%dI" % (n + 1), raw[:tbl])
        hdr = None
        if hdr_plain[0] == tbl and hdr_plain[n] == csize:
            hdr = hdr_plain
        else:
            hdrb = bytearray(raw[:tbl])
            self.crypt.decrypt(hdrb, (key - 1) & 0xFFFFFFFF)
            cand = struct.unpack_from("<%dI" % (n + 1), bytes(hdrb))
            if cand[0] == tbl and cand[n] == csize:
                hdr = cand
        if hdr is None:
            return None
        data = b""
        for i in range(n):
            sc = hdr[i]
            ec = hdr[i + 1] - sc
            chunk = raw[sc:sc + ec]
            if len(chunk) != self.sector and (fsize - len(data)) > len(chunk):
                if chunk[:1] == b"\x00":
                    return None  # explode 槽（本探针不展开；j 文件预期 zlib/明文）
                if chunk[:1] == b"\x02":
                    chunk = chunk[1:]
                chunk = zlib.decompress(chunk)
            data += chunk
        return data[:fsize]

    def close(self):
        self.f.close()


# ---------- JASS 文本机械解析（token 级，非行为实现） ----------

CALL_RE = re.compile(r"^\s*(?:call\s+|set\s+[^\s=]+\s*=\s*|return\s+)"
                     r"([A-Za-z_][A-Za-z0-9_]*)")
# 表达式位调用全扫：`Name(` 形态（JASS 函数调用在任意表达式位置合法——if 条件/算式/RHS）。
EXPR_CALL_RE = re.compile(r"\b([A-Za-z_][A-Za-z0-9_]*)\s*\(")
JASS_KEYWORDS = {
    "call", "set", "return", "if", "then", "else", "elseif", "endif", "loop",
    "exitwhen", "endloop", "local", "function", "endfunction", "takes",
    "returns", "nothing", "array", "and", "or", "not", "globals",
    "endglobals", "constant", "native", "type", "extends",
}
FUNC_HEAD_RE = re.compile(r"^\s*(?:constant\s+)?native\s+([A-Za-z_][A-Za-z0-9_]*)\s+takes")
NATIVE_DECL_RE = re.compile(r"^\s*(?:constant\s+)?native\s+([A-Za-z_][A-Za-z0-9_]*)\s+takes([^//]*)")
FUNC_DEF_RE = re.compile(r"^\s*function\s+([A-Za-z_][A-Za-z0-9_]*)\s+takes")


def parse_functions(text):
    """返回 {函数名: [体行]}——机械行扫，endfunction 闭合。"""
    funcs = {}
    cur = None
    for ln in text.splitlines():
        m = FUNC_DEF_RE.match(ln)
        if m:
            cur = m.group(1)
            funcs[cur] = []
            continue
        if cur is not None:
            if ln.strip().startswith("endfunction"):
                cur = None
            else:
                funcs[cur].append(ln)
    return funcs


def parse_natives(text):
    """返回 {native 名: 签名原文}（common.j native 声明=主 JASS 域名集证据）。"""
    out = {}
    for ln in text.splitlines():
        m = NATIVE_DECL_RE.match(ln)
        if m:
            out[m.group(1)] = m.group(2).strip()
    return out


def body_calls(lines):
    """函数体语句序（call/set/return 起头记被调名；分支/循环行原样带出供上下文判读）。"""
    seq = []
    for ln in lines:
        s = ln.strip()
        if not s or s.startswith("//"):
            continue
        m = CALL_RE.match(ln)
        if m:
            seq.append(("call", m.group(1), s))
            continue
        kw = s.split(None, 1)[0] if s else ""
        if kw in ("if", "else", "elseif", "endif", "loop", "exitwhen",
                  "endloop", "set", "return", "local", "globals", "endglobals"):
            seq.append(("stmt", kw, s))
    return seq


def line_expr_calls(ln, funcs, natives):
    """单行全位置调用名序（左→右；关键字排除；`function X` 引用形态无括号不被捕获）。"""
    out = []
    for m in EXPR_CALL_RE.finditer(ln):
        nm = m.group(1)
        if nm in JASS_KEYWORDS:
            continue
        if nm in natives or nm in funcs:
            out.append(nm)
    return out


def walk(name, funcs, natives, path, seen, out, depth):
    """DFS 内联（全位置）：native→emit；BJ/地图函数→递归（环守卫）；未知名→emit unknown。"""
    tag = "/".join(path + [name])
    if name in natives:
        out.append(("native", name, tag))
        return
    if name in funcs:
        if name in seen or depth > 24:
            out.append(("cycle", name, tag))
            return
        seen = seen | {name}
        for ln in funcs[name]:
            s = ln.strip()
            if not s or s.startswith("//"):
                continue
            for nm in line_expr_calls(ln, funcs, natives):
                walk(nm, funcs, natives, path + [name], seen, out, depth + 1)
        return
    out.append(("unknown", name, tag))


def main():
    inst, out_path = sys.argv[1], sys.argv[2]
    lines = []

    def emit(s):
        lines.append(s)

    # ① 生效 scripts\common.j / scripts\blizzard.j
    texts = {}
    for target in (b"scripts\\common.j", b"scripts\\blizzard.j"):
        hit = None
        for mpq in CHAIN:
            p = os.path.join(inst, mpq)
            if not os.path.isfile(p):
                continue
            a = Arch(p, 0)
            bi = a.find(target)
            stat = "HIT block=%d" % bi if bi is not None else "miss"
            if bi is not None and hit is None:
                data = a.read(target)
                if data is not None:
                    hit = (mpq, data)
                    stat += " (read ok)"
                else:
                    stat += " (读取失败：非 zlib/明文槽)"
            a.close()
            emit("%s %s: %s" % (target.decode(), mpq, stat))
        assert hit is not None, target
        mpq, data = hit
        key = target.decode().split("\\")[-1]
        texts[key] = data.decode("utf-8", errors="replace")
        emit("source=%s path=%s size=%d sha256=%s"
             % (mpq, target.decode(), len(data), hashlib.sha256(data).hexdigest()))

    # ② Booty Bay war3map.j（war3.mpq → (2)BootyBay.w3m → HM3W → 嵌套 MPQ@0x200）
    w = Arch(os.path.join(inst, "war3.mpq"), 0)
    blob = w.read(b"(2)BootyBay.w3m")
    assert blob is not None and blob[:4] == b"HM3W", "BootyBay 提取失败"
    fd, tmp = tempfile.mkstemp(suffix=".mpq")
    with os.fdopen(fd, "wb") as f:
        f.write(blob[0x200:])
    nested = Arch(tmp, 0)
    jbytes = nested.read(b"war3map.j")
    nested.close()
    os.unlink(tmp)
    w.close()
    assert jbytes is not None, "war3map.j 提取失败"
    texts["war3map.j"] = jbytes.decode("utf-8", errors="replace")
    emit("source=war3.mpq path=(2)BootyBay.w3m\\war3map.j size=%d sha256=%s"
         % (len(jbytes), hashlib.sha256(jbytes).hexdigest()))
    emit("map HM3W sha256=%s size=%d" % (hashlib.sha256(blob).hexdigest(), len(blob)))

    # ③ native 域集（common.j 声明）+ 全域函数定义（编译单元=common+blizzard+war3map 串接）
    natives = parse_natives(texts["common.j"])
    emit("common.j native 声明数=%d" % len(natives))
    funcs = {}
    for key in ("common.j", "blizzard.j", "war3map.j"):
        f = parse_functions(texts[key])
        emit("%s 函数定义数=%d" % (key, len(f)))
        for k, v in f.items():
            funcs.setdefault(k, v)  # 同名后定义覆盖（编译单元串接序）
    emit("编译单元函数总数=%d" % len(funcs))

    # ④ SetPlayerAlliance 调用方定位（停点核对）
    for key in ("blizzard.j", "war3map.j", "common.j"):
        for fname, body in parse_functions(texts[key]).items():
            for ln in body:
                if re.search(r"\bSetPlayerAlliance\b", ln):
                    emit("停点 native 调用方: %s :: %s -> %s" % (key, fname, ln.strip()))

    # ⑤ main() 闭包（全位置调用扫描+DFS 内联；语句行带出供分支判读）
    assert "main" in funcs, "war3map.j main 缺失"
    out_seq = []
    for kind, val, raw in body_calls(funcs["main"]):
        if kind == "call":
            walk(val, funcs, natives, ["main"], set(), out_seq, 0)
        else:
            out_seq.append(("stmt", val, raw))
    emit("main 闭包条目数=%d（含语句行）" % len(out_seq))

    # 停点=首个 native SetPlayerAlliance
    stop_idx = None
    for i, (kind, name, tag) in enumerate(out_seq):
        if kind == "native" and name == "SetPlayerAlliance":
            stop_idx = i
            break
    assert stop_idx is not None, "闭包内未见 SetPlayerAlliance（与 Y 刀停点矛盾，须人工核）"
    emit("停点索引=%d（闭包内首现 SetPlayerAlliance）" % stop_idx)

    # ⑥ 停点后 native 带（去重保序 + 逐条含路径）
    band = [(n, t) for k, n, t in out_seq[stop_idx:] if k == "native"]
    emit("停点后 native 调用总次数=%d 去重数=%d" % (len(band), len(dict.fromkeys(n for n, _ in band))))
    emit("---- 停点后 native 序列（逐条：名 [调用路径]）----")
    for n, t in band:
        emit("NATV %s  [%s]" % (n, t))
    unk = [(n, t) for k, n, t in out_seq[stop_idx:] if k in ("unknown", "cycle")]
    emit("---- 未解析/环名（人工归域）----")
    for n, t in unk:
        emit("UNK %s  [%s]" % (n, t))

    # ⑦ 关键函数体原文（InitBlizzard 带+带内全部中间函数；写码窗消费不回读 raw 语料）
    emit("---- 函数体原文（机械带出）----")
    wanted = ["main", "InitBlizzard"] + list(dict.fromkeys(
        t.split("/")[-2] for _, t in band if "/" in t))
    for fname in dict.fromkeys(wanted):
        if fname in funcs:
            emit("== function %s ==" % fname)
            for ln in funcs[fname]:
                emit("| " + ln.rstrip())

    # ⑧ JASS 侧值域常量（common.j globals 原文——族值域门的语料侧证据）
    emit("---- common.j 族常量原文（值=Convert* 恒等实参，增补T 定谳）----")
    fam_keys = ("ALLIANCE_", "PLAYER_SLOT_STATE_", "MAP_CONTROL_",
                "PLAYER_STATE_", "GAME_SPEED_", "VERSION_",
                "PLAYER_NEUTRAL_", "bj_MAX_PLAYERS", "bj_MAX_PLAYER_SLOTS",
                "bj_PLAYER_NEUTRAL_VICTIM", "MAP_SPEED_")
    for src in ("common.j", "blizzard.j"):
        for ln in texts[src].splitlines():
            s = ln.strip()
            if s.startswith("constant") and any(k in s for k in fam_keys):
                emit("CONST[%s] " % src[:1] + s)

    open(out_path, "w", encoding="utf-8", newline="\n").write("\n".join(lines))
    print("\n".join(lines[:8]))
    print("... 输出 %d 行 sha256=%s" % (len(lines), hashlib.sha256(
        open(out_path, "rb").read()).hexdigest()))


if __name__ == "__main__":
    main()
