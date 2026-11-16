# -*- coding: utf-8 -*-
# ev-p2-deathsource_commonj.py — E-0247 语料探针（零桥，纯原版文件读）
# 目的：从 testdata MPQ 覆盖序抽 scripts\common.j，钉死亡事件族语料事实：
#   ①unitevent/playerunitevent/widgetevent 常量的 Convert* 枚举值（EVENT_UNIT_DEATH 等）
#   ②死亡族 native 声明原文（TriggerRegisterDeathEvent/TriggerRegisterUnitEvent/
#     TriggerRegisterPlayerUnitEvent/TriggerRegisterFilterUnitEvent）
# 复用：parallel-ev-damage-20261116_commonj.py 的开档/双表解密/read_file（E-0093 镜像）。
# 用法: python -I ev-p2-deathsource_commonj.py <安装目录> <输出txt>
# 确定性：无时间戳；连续两次运行同 sha256。
import hashlib, importlib.util, os, sys

_HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, _HERE)
_spec = importlib.util.spec_from_file_location(
    "dmg_commonj", os.path.join(_HERE, "parallel-ev-damage-20261116_commonj.py"))
_dmg = importlib.util.module_from_spec(_spec)
_spec.loader.exec_module(_dmg)
CHAIN, find, read_file = _dmg.CHAIN, _dmg.find, _dmg.read_file


def main():
    inst, out = sys.argv[1], sys.argv[2]
    lines = []
    target = b"scripts\\common.j"
    hit = None
    import struct
    from probe_e0006_decrypt import Crypt
    for mpq in CHAIN:
        p = os.path.join(inst, mpq)
        if not os.path.isfile(p):
            continue
        f = open(p, "rb")
        head = f.read(0x20)
        magic, _, asize, ver, shift, hpos, bpos, hs, bc = struct.unpack("<4sIIHHIIII", head)
        assert magic == b"MPQ\x1a", p
        c = Crypt()
        f.seek(hpos)
        hb = bytearray(f.read(hs * 16))
        c.decrypt(hb, c.hash_string(b"(hash table)", 3))
        hh = [struct.unpack_from("<4I", hb, i * 16) for i in range(hs)]
        f.seek(bpos)
        bb = bytearray(f.read(bc * 16))
        c.decrypt(bb, c.hash_string(b"(block table)", 3))
        bl = [struct.unpack_from("<4I", bb, i * 16) for i in range(bc)]
        arch = {"f": f, "crypt": c, "hash": hh, "blocks": bl, "hash_size": hs,
                "sector": 0x200 << (shift & 0x1F)}
        bi = find(arch, target)
        lines.append("%s: %s" % (mpq, "HIT block=%d" % bi if bi is not None else "miss"))
        if bi is not None and hit is None:
            data = read_file(arch, bi, target)
            if data is not None:
                hit = (mpq, data)
            else:
                lines[-1] += " (读取失败：非 zlib/明文槽)"
    if hit is None:
        lines.append("RESULT: no-extractable-hit")
        open(out, "w", encoding="utf-8").write("\n".join(lines))
        print("\n".join(lines))
        return
    mpq, data = hit
    sha = hashlib.sha256(data).hexdigest()
    lines.append("source=%s path=scripts\\common.j size=%d sha256=%s" % (mpq, len(data), sha))
    text = data.decode("utf-8", errors="replace")
    const_types = ("unitevent", "playerunitevent", "widgetevent", "playerevent")
    natives = ("TriggerRegisterDeathEvent", "TriggerRegisterUnitEvent",
               "TriggerRegisterPlayerUnitEvent", "TriggerRegisterFilterUnitEvent")
    for ln in text.splitlines():
        s = ln.strip()
        if "constant" in s and any((" %s " % t) in s for t in const_types) and "=" in s:
            lines.append("CONST: " + s)
        elif any(("native " in s or "constant native" in s) and k in s for k in natives):
            lines.append("DECL: " + s)
    open(out, "w", encoding="utf-8").write("\n".join(lines))
    print("\n".join(lines))


if __name__ == "__main__":
    main()
