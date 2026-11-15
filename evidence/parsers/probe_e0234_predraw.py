# -*- coding: utf-8 -*-
"""E-0234 predraw 链+渲染态真身班·机械复核探针（2026-11-15 取证班·m 轮）。

输入：evidence/raw/out-*e0234m-*.json + 原档混合模式表对零桥直读。
断言面：五定谳——
  J GL predraw 四域签名（光照/雾/深度/纹理混合）+共享尾步
  K eb230 纹理单元环+混合域（bind/env 模式/混合表对/alpha 测试 1/255）
  L 6f0e6bc0=裁剪矩形并集（交集钳位/空复位全视口）
  M 6f0e54f0=渲染态脏 flush（0x52c 值源+0x538 影子→设备槽1 apply）
  N 6f0e5840=纹理级暂存+变更检测（0x38c/0x508→0x520 脏位）+混合表对值
双跑同哈希纪律循 E-0150。
"""
import json
import glob
import hashlib
import os
import struct
import sys

DIGEST = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
HERE = os.path.dirname(os.path.abspath(__file__))
RAWS = os.path.join(HERE, "..", "raw")
SUMM = os.path.join(HERE, "..", "summaries", "e0234-predraw.txt")
DLL = os.path.join(HERE, "..", "..", "testdata", "WarcraftIIIFrozenThrone", "Game.dll")

CHECKS = []
LINES = []


def check(name, cond, detail=""):
    CHECKS.append((name, bool(cond), detail))
    LINES.append(("PASS" if cond else "FAIL") + f": {name}" + (f" {detail}" if detail else ""))
    if not cond:
        print(f"FAIL: {name} {detail}")


def main():
    bodies = {}
    for path in sorted(glob.glob(os.path.join(RAWS, "out-*e0234m-*.json"))):
        d = json.load(open(path, encoding="utf-8"))
        for r in d.get("results", []):
            res = r.get("result")
            if not isinstance(res, dict):
                continue
            for c in res.get("content", []):
                try:
                    j = json.loads(c["text"])
                except Exception:
                    continue
                dg = j.get("subject", {}).get("digest", {}).get("sha256", "")
                if dg:
                    check("digest", dg == DIGEST, dg[:16])
                for it in (j.get("normalized_result") or {}).get("items", []) or []:
                    if it.get("status") == "ok":
                        bodies[it.get("address")] = it.get("pseudocode") or ""

    # ── J predraw 四域签名 ──
    pc = bodies.get("0x6f0ead80", "")
    check("fJ:gl-light", "glLightf" in pc and "glLightfv" in pc and "glEnable" in pc)
    pc = bodies.get("0x6f0eac20", "")
    check("fJ:gl-fog", "glFogi" in pc and "glFogf" in pc and "glFogfv" in pc)
    pc = bodies.get("0x6f0eaa60", "")
    check("fJ:gl-depth", "glDepthFunc" in pc and "glDrawBuffer" in pc)
    pc = bodies.get("0x6f0eb230", "")
    check("fJ:gl-texblend", "glBindTexture" in pc and "glBlendFunc" in pc
          and "glAlphaFunc" in pc and "glTexEnvi" in pc)
    # D3D 对偶链（签名级：内部 D3D 包装族无 GL 直调）。
    for a in ("0x6f0efb60", "0x6f0efac0", "0x6f0ef940", "0x6f0efe30"):
        pc = bodies.get(a, "")
        check(f"fJ:d3d-{a[-4:]}-no-gl", "gl" not in pc.replace("global", ""), a)
    pc = bodies.get("0x6f0efe30", "")
    check("fJ:d3d-efe30-shares-5200", "FUN_6f0e5200" in pc,
          "与 GL eb230 共享 5200（alpha ref 域）")

    # ── K eb230 混合域细面 ──
    pc = bodies.get("0x6f0eb230", "")
    check("fK:unit-loop", "in_ECX[0x2b]" in pc and "0xde1" in pc and "0x8078" in pc)
    check("fK:env-mode", "0x2300" in pc and "0x2200" in pc and "0x2100" in pc,
          "ENV/ENV_MODE/MODULATE 基址")
    check("fK:blend-tables", "DAT_6fb66c30" in pc and "DAT_6fb66c48" in pc)
    check("fK:alpha-1255", "0.003921569" in pc and "0x206" in pc and "FUN_6f0e5200" in pc,
          "×1/255 byte 归一+GL_GREATER")
    check("fK:blend-off", "0xbe2" in pc and "0xbc0" in pc, "GL_BLEND/GL_ALPHA_TEST")
    # 混合模式表对零桥直读。
    data = open(DLL, "rb").read()
    check("dll-digest", hashlib.sha256(data).hexdigest() == DIGEST)
    e_lfanew = struct.unpack_from("<I", data, 0x3C)[0]
    coff = e_lfanew + 4
    nsec = struct.unpack_from("<H", data, coff + 2)[0]
    opt_size = struct.unpack_from("<H", data, coff + 16)[0]
    opt = coff + 20
    base = struct.unpack_from("<I", data, opt + 28)[0]
    check("dll-image-base", base == 0x6F000000)
    secs = []
    for i in range(nsec):
        s = opt + opt_size + i * 40
        vsize, vaddr, rawsize, rawptr = struct.unpack_from("<IIII", data, s + 8)
        secs.append((vaddr, vsize, rawptr, rawsize))
    def rd(va, n):
        rva = va - base
        for vaddr, vsize, rawptr, rawsize in secs:
            if vaddr <= rva < vaddr + max(vsize, rawsize):
                off = rawptr + (rva - vaddr)
                return [struct.unpack_from("<I", data, off + i * 4)[0] for i in range(n)]
        return None
    check("fK:blend-src-table", rd(0x6FB66C30, 6) ==
          [0x1, 0x302, 0x302, 0x302, 0x306, 0x306], str(rd(0x6FB66C30, 6)))
    check("fK:blend-dst-table", rd(0x6FB66C48, 6) ==
          [0x0, 0x303, 0x303, 0x1, 0x0, 0x300], str(rd(0x6FB66C48, 6)))

    # ── L 裁剪并集 ──
    pc = bodies.get("0x6f0e6bc0", "")
    check("fL:clip-active", "*param_1 = 1" in pc)
    check("fL:clip-clamp", pc.count("param_1[1]") >= 3 and pc.count("param_1[4]") >= 3,
          "四向钳位写回")
    check("fL:clip-reset", "param_1[3] = param_1[6]" in pc and "param_1[4] = param_1[5]" in pc,
          "空交集=复位全视口 {0,0,[6]w,[5]h}")

    # ── M 渲染态脏 flush ──
    pc = bodies.get("0x6f0e54f0", "")
    check("fM:dirty-loop", "in_ECX[10]" in pc and "in_ECX[0xb]" in pc)
    check("fM:row-52c", "in_ECX[0x14b] + iVar3 * 0x14" in pc, "值源行 0x52c+idx*0x14（E-0106 §⑨）")
    check("fM:shadow-538", "in_ECX[0x14e] + iVar3 * 0xc" in pc, "影子 0x538+idx*0xc")
    check("fM:slot1-apply", "(**(code **)(*in_ECX + 4))(iVar3)" in pc, "差异→设备槽1 apply")
    check("fM:flag-clear", "piVar1[4] = 0" in pc and "in_ECX[10] = 0" in pc)

    # ── N 纹理级暂存+变更检测 ──
    pc = bodies.get("0x6f0e5840", "")
    check("fN:stage-38c", "in_ECX + 0x38c" in pc and "0x398" in pc, "暂存域 0x38c..0x39c")
    check("fN:shadow-508", "in_ECX + 0x508" in pc)
    check("fN:dirty-520", "in_ECX + 0x520) = 1" in pc and "in_ECX + 0x520) = 0" in pc)

    ok = all(c for _, c, _ in CHECKS)
    LINES.append(f"TOTAL {'PASS' if ok else 'FAIL'} {sum(c for _, c, _ in CHECKS)}/{len(CHECKS)}")
    if "--summary" in sys.argv:
        open(SUMM, "w", encoding="utf-8", newline="\n").write("\n".join(LINES) + "\n")
    print(LINES[-1])
    return 0 if ok else 1


if __name__ == "__main__":
    sys.exit(main())
