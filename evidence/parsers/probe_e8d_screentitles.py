# probe v1  2026-11-10  E-0008c 屏幕描述符表标题串本地解码
# 输入: evidence/raw/out-20261110041626-e8c-screentable-rd3q.json (sha256 b2709ce7c824051e5944aac20408b02f0dae70a31aa34e0dae60392675570018)
#       testdata/WarcraftIIIFrozenThrone/Game.dll (sha256 e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a)
# 用法: python -I probe_e8d_screentitles.py <e8c_out.json> <game_dll> <输出摘要>
# 作用: 解析 0x6fb69040 屏幕描述符表（24×12B {标题串VA,构建函数VA,音频索引}），
#       按 PE 段表 RVA→文件偏移本地读标题串（不占 REA 桥）。
# 交叉锚: 描述符#20 标题串 VA 0x6f97ba50 应读出 "TeamSetup"（E-0008 桥读已证该处内容）。
import hashlib
import json
import struct
import sys

EXPECT_DLL = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
BASE = 0x6F000000


def main():
    src, dll, dst = sys.argv[1], sys.argv[2], sys.argv[3]
    h = hashlib.sha256(open(dll, "rb").read()).hexdigest()
    assert h == EXPECT_DLL, "Game.dll 哈希不符: %s" % h
    blob = open(dll, "rb").read()

    # PE 段表 (i386)
    pe = struct.unpack_from("<I", blob, 0x3C)[0]
    assert blob[pe:pe + 4] == b"PE\0\0"
    nsec = struct.unpack_from("<H", blob, pe + 6)[0]
    opt = struct.unpack_from("<H", blob, pe + 20)[0]
    secs = []
    for i in range(nsec):
        off = pe + 24 + opt + i * 40
        name = blob[off:off + 8].rstrip(b"\0").decode()
        vsize, va, rsize, raw = struct.unpack_from("<IIII", blob, off + 8)
        secs.append((name, va, vsize, raw, rsize))

    def va2off(va):
        rva = va - BASE
        for name, sva, vsize, raw, rsize in secs:
            if sva <= rva < sva + max(vsize, rsize):
                return raw + (rva - sva)
        raise ValueError("unmapped VA 0x%x" % va)

    def cstr(va, cap=64):
        o = va2off(va)
        e = blob.find(b"\0", o, o + cap)
        return blob[o:e].decode("ascii", "replace")

    # 锚点自检: GlueMusic@0x6f97c114 / TeamSetup@0x6f97ba50 (E-0008 桥读)
    assert cstr(0x6F97C114) == "GlueMusic", "锚点 GlueMusic 失败"
    assert cstr(0x6F97BA50) == "TeamSetup", "锚点 TeamSetup 失败"

    doc = json.load(open(src, encoding="utf-8"))
    nr = json.loads(doc["results"][1]["result"]["content"][0]["text"])["normalized_result"]
    data = bytes.fromhex(nr["bytes_hex"])
    rows = [struct.unpack_from("<IIi", data, i * 12) for i in range(len(data) // 12)]

    out = ["E-0008c 屏幕描述符表 @0x6fb69040（probe_e8d_screentitles.py v1）",
           "源: %s" % src, "Game.dll sha256: %s" % h, "",
           "枚举 | 标题串VA     | 标题(FrameDef名)       | 构建函数   | 音频索引", "-" * 88]
    for i, (tva, fva, aud) in enumerate(rows):
        out.append(" %2d  | 0x%08x | %-22s | 0x%08x | %d" % (i, tva, cstr(tva), fva, aud))
    # SetScreen(FUN_6f2e6520) 调用方（xrefs，同源 out 第 3 个调用）
    xr = json.loads(doc["results"][2]["result"]["content"][0]["text"])["normalized_result"]
    out += ["", "FUN_6f2e6520 (SetScreen) xrefs: %d 处" % len(xr), "  " + " ".join(xr)]
    open(dst, "w", encoding="utf-8", newline="\n").write("\n".join(out) + "\n")
    print("written %s (%d rows)" % (dst, len(rows)))


if __name__ == "__main__":
    main()
