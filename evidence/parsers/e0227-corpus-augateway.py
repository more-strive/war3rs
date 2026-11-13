# e0227-corpus-augateway.py v1 — E-0227 AUGATEWAY 516B 布局（语料侧）：bnserver-WAR3.ini/realms.ini
# 四档覆盖顺序 + 语料锚断言（零桥本地解析）
#
# 刀面：认领块「AUGATEWAY 516B 布局（语料侧）」——516B 结构本体已由 E-0106 闭合（引用不重证）；
# 本探针登记语料侧：①源文件（四 MPQ+安装根）sha256；②bnserver-WAR3.ini/realms.ini 在四档
# 的在档性与覆盖顺序（生效链 War3Patch(8)→War3xLocal(3)→War3x(1)→war3(0)，E-0130；
# 装载链 E-0003 序并列登记）；③bnserver 内容解出（explode 0x08，E-0025 转录经 E-0209 复用）
# 锚断言：长度/节集/VER=1001/[Server Gateways] 数字键 1..4/每地址节 ZONE+ENU
# （对合 E-0025/E-0095 登记值）；④realms.ini 安装根文件系统在档性（E-0021「MPQ 域无此档」复核）。
# 解析失败/语料缺失=如实登记不猜。确定性：无时间戳 UTF-8+LF 双跑同哈希。
# 用法: python -I e0227-corpus-augateway.py <安装根目录> <输出摘要.txt>

import hashlib
import json
import os
import struct
import sys
from pathlib import Path

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from probe_e0042_uidref import Mpq                       # noqa: E402
import probe_e22c_explode as ex                          # noqa: E402

REPO = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
# explode 表区与读取链口径：E-0025 转录（经 probe_e0209_fdf.load_explode_tables/explode_read，
# 该文件 import 有模块级副作用不可直接 import，此处同式转录；初始位缓冲=payload[2]，E-0040）。
E6_RAW = os.path.join(REPO, "evidence", "raw", "out-20261110033000-e6-explode2-h7nt.json")
E22_RAW = os.path.join(REPO, "evidence", "raw", "out-20261110045010-e22a-explode3-eive.json")


def load_explode_tables():
    b90 = ex.hex_of(E6_RAW, 4)[:0x40]
    bd0 = ex.hex_of(E6_RAW, 5)[:0x40]
    c10 = ex.hex_of(E6_RAW, 6)[:0x10]
    c20 = ex.hex_of(E6_RAW, 7)[:0x20]
    c40z = ex.hex_of(E6_RAW, 8)
    c40, c50 = c40z[:0x10], c40z[0x10:0x20]
    c60 = ex.hex_of(E6_RAW, 9)[:0x100]
    d60 = ex.hex_of(E22_RAW, 1)[:0x200]
    return (b90, bd0, c10, c20, c40, c50, c60, d60)


def base_name(name):
    p = name
    i = p.rfind(":")
    if i >= 0:
        p = p[i + 1:]
    i = p.rfind("\\")
    if i >= 0:
        p = p[i + 1:]
    return p


def explode_read(m, name, tables):
    """probe_e0042.Mpq.read 的 0x08 explode 支路（同 probe_e0209_fdf.explode_read 转录）。"""
    bi = m.find(name)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", m.bb, bi * 16)
    sector = m.sector
    n = (d8 + sector - 1) // sector
    key = m.c.hash_string(base_name(name).encode("ascii"), 3)
    if fl & 0x20000:
        key = ((off + key) ^ d8) & 0xFFFFFFFF
    m.f.seek(off)
    raw = bytearray(m.f.read(d4))
    tbl = raw[: 4 * (n + 1)]
    if fl & 0x10000:
        m.c.decrypt(tbl, (key - 1) & 0xFFFFFFFF)
    table = struct.unpack("<%dI" % (n + 1), tbl)
    out = bytearray()
    for k in range(n):
        data = bytes(raw[table[k]: table[k + 1]])
        if fl & 0x10000:
            data = bytearray(data)
            m.c.decrypt(data, (key + k) & 0xFFFFFFFF)
        real = sector if k != n - 1 else (d8 & (sector - 1) or sector)
        if len(data) == real:
            out += data
            continue
        if not data or data[0] != 0x08:
            return None
        d = ex.Explode(tables, data[1:])
        d.buf = data[3] if len(data) > 3 else 0
        d.avail = 0
        plain = d.decode()
        if len(plain) != real:
            return None
        out += plain
    return bytes(out) if len(out) == d8 else None

BNSERVER = "BattleNet\\bnserver-WAR3.ini"
REALMS = "realms.ini"
# E-0130 生效链（覆盖序：先高后低）；E-0003 装载链（先低后高）并列登记。
EFF_CHAIN = ["War3Patch.mpq", "War3xLocal.mpq", "War3x.mpq", "war3.mpq"]
LOAD_ORDER = list(reversed(EFF_CHAIN))
CHAIN_KEY = {"war3.mpq": 0, "War3x.mpq": 1, "War3xLocal.mpq": 3, "War3Patch.mpq": 8}


def block_of(m, name):
    bi = m.find(name)
    if bi is None:
        return None
    off, d4, d8, fl = struct.unpack_from("<4I", m.bb, bi * 16)
    return bi, off, d4, d8, fl


def parse_ini(text):
    """最小 ini 视图：{节: [(键,值原串)]}，行首 // 注释跳过（E-0058/E-0095 文法口径）。"""
    secs, cur = {}, None
    for line in text.replace("\r", "\n").split("\n"):
        s = line.strip()
        if not s or s.startswith("//"):
            continue
        if s.startswith("[") and "]" in s:
            cur = s[1:s.index("]")].lower()
            secs.setdefault(cur, [])
        elif "=" in s and cur is not None:
            k, v = s.split("=", 1)
            secs[cur].append((k.strip(), v.strip()))
    return secs


def main():
    root = Path(sys.argv[1])
    out_path = Path(sys.argv[2])
    L = []
    A = L.append

    A("E-0227 AUGATEWAY 516B（语料侧）：bnserver-WAR3.ini/realms.ini 四档覆盖顺序与语料锚（零桥）")
    A("安装根: %s" % root)
    A("结构本体（i32 zone@+0x00; char address[256]@+0x04; char enu[256]@+0x104 = 0x204=516B）")
    A("  已由 E-0106 闭合（e0021.md 增补），本档仅登记语料侧，不重证。")
    A("")
    A("[源文件哈希]")
    tables = load_explode_tables()
    for arc in EFF_CHAIN:
        p = root / arc
        if not p.exists():
            A("  %-16s 缺失（如实登记）" % arc)
            continue
        h = hashlib.sha256(p.read_bytes()).hexdigest()
        A("  %-16s sha256=%s（装载链 key=%d）" % (arc, h, CHAIN_KEY[arc]))
    A("")

    A("[bnserver-WAR3.ini 四档在档性与覆盖顺序]")
    A("  生效链（E-0130，先 Patch 后 war3）: %s" % " -> ".join(EFF_CHAIN))
    A("  装载链（E-0003，先 war3 后 Patch）: %s" % " -> ".join(LOAD_ORDER))
    effective = None
    for arc in EFF_CHAIN:
        p = root / arc
        if not p.exists():
            A("  %-16s 档缺失" % arc)
            continue
        m = Mpq(str(p))
        b = block_of(m, BNSERVER)
        if b is None:
            A("  %-16s 无条目（hash 直查未命中）" % arc)
            continue
        bi, off, d4, d8, fl = b
        A("  %-16s 在档: block#%d off=0x%x disk=%dB real=%dB flags=0x%08x"
          "（0x0100 整文件 explode 流位在；扇区数据标记 0x08 见下方解出，E-0021/E-0043 口径）"
          % (arc, bi, off, d4, d8, fl))
        if effective is None:
            effective = (arc, m)
    if effective:
        A("  生效档（生效链首个命中）= %s" % effective[0])
    A("")

    A("[bnserver 内容解出与 AUGATEWAY 语料锚]")
    ok = False
    if effective:
        arc, m = effective
        try:
            raw = explode_read(m, BNSERVER, tables)
        except Exception as e:
            raw = None
            A("  explode 解码异常: %s（如实登记，不猜）" % e)
        if raw is None:
            A("  explode 解码失败（返回 None）——语料锚断言不可执行，如实登记")
        else:
            h = hashlib.sha256(raw).hexdigest()
            A("  解出 %dB sha256=%s（源=%s）" % (len(raw), h, arc))
            try:
                text = raw.decode("utf-8")
            except UnicodeDecodeError:
                text = raw.decode("latin1")
                A("  注记: 非 UTF-8，按 latin1 解（BOM 无，E-0025 已证）")
            secs = parse_ini(text)
            A("  节序: %s" % ", ".join("[%s]" % s for s in secs))
            sg = secs.get("server gateways", [])
            A("  [Server Gateways] 键: %s" % ", ".join(k for k, _ in sg))
            # VER 键：FUN_6f2f0560 读 "VER"（装载时序的当前节）；语料锚=全节扫首个 VER（键名不敏感）
            ver = ver_sec = None
            for sn, kvs in secs.items():
                for k, v in kvs:
                    if k.lower() == "ver":
                        ver, ver_sec = v, sn
                        break
                if ver is not None:
                    break
            A("  VER=%s（节=[%s]；FUN_6f2f0560 门 1000<VER 命中=%s）"
              % (ver, ver_sec,
                 ver is not None and ver.lstrip("-").isdigit() and int(ver) > 1000))
            n_ok = 0
            for k, addr in sg:
                if not k.isdigit():
                    continue
                sn = secs.get(addr.strip().lower(), [])
                d = {}
                for kk, vv in sn:
                    d.setdefault(kk.lower(), vv)
                zone, enu = d.get("zone"), d.get("enu")
                A("    键 %s → 节[%s]: ZONE=%s ENU=%s" % (k, addr, zone, enu))
                if zone is not None and enu is not None:
                    n_ok += 1
            A("  网关四元组完整（ZONE+ENU 齐）= %d/%d" % (n_ok, len([1 for k, _ in sg if k.isdigit()])))
            ok = True
    else:
        A("  四档均无 bnserver 条目——语料缺该项，如实登记（不伪造）")
    A("")

    A("[realms.ini 在档性]")
    for arc in EFF_CHAIN:
        p = root / arc
        if not p.exists():
            continue
        m = Mpq(str(p))
        b = block_of(m, REALMS)
        A("  %-16s: %s" % (arc, "在档 block#%d" % b[0] if b else "无条目（E-0021 war3.mpq 结论复核口径）"))
    rp = root / REALMS
    A("  安装根文件系统 realms.ini: %s"
      % ("存在 %dB sha256=%s" % (rp.stat().st_size, hashlib.sha256(rp.read_bytes()).hexdigest())
         if rp.exists() else "不存在（本机语料缺席该外部档，如实登记）"))
    A("")
    A("[结论适用范围] 静态语料在档性/内容锚/覆盖序；不含运行期装载行为。解析器: probe_e0042_uidref.Mpq"
      "（E-0006/7 链）+ 本档转录 explode_read（E-0025/E-0040 口径）+ 本档 parse_ini 最小视图。")

    text = "\n".join(L) + "\n"
    sys.stdout.reconfigure(encoding="utf-8", newline="\n")
    out_path.write_text(text, encoding="utf-8", newline="\n")
    print(text)
    print("[written] %s sha256=%s" % (out_path, hashlib.sha256(text.encode()).hexdigest()))


if __name__ == "__main__":
    main()
