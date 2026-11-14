# E-0229 增补刀O-W（对象数据班·合入链/MetaData 映射批）raw 断言脚本。
#
# 输入：evidence/raw/out-20261114*e0229{o,p,q,r,s,t,u,v,w}*.json ×9（本班 9 job 44 调用）。
# 输出：stdout=摘要（evidence/summaries/e0229-objdb-merge-chain.txt 的生成源）。
# 纪律：python -I 直跑；断言计数全部命中才输出（fail-fast）；双跑 stdout 同哈希。
import glob
import hashlib
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
RAW_DIR = os.path.join(HERE, "..", "raw")
TARGET = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"

PASS = 0
FAIL = 0


def check(name, cond, detail=""):
    global PASS, FAIL
    if cond:
        PASS += 1
        print(f"[PASS] {name}")
    else:
        FAIL += 1
        print(f"[FAIL] {name} {detail}")


def load(tag):
    files = sorted(glob.glob(os.path.join(RAW_DIR, f"out-20261114*e0229{tag}-*.json")))
    assert len(files) == 1, (tag, files)
    with open(files[0], encoding="utf-8") as f:
        raw = json.load(f)
    return files[0], raw


def results_of(raw):
    out = []
    for r in raw["results"]:
        body = r["result"]["content"][0]["text"]
        nr = json.loads(body)
        out.append((r["call"], nr))
    return out


def pseudo(nr):
    v = nr.get("normalized_result", "")
    return v if isinstance(v, str) else ""


def subject_ok(nr):
    d = nr.get("subject", {}).get("digest", {}).get("sha256", "")
    return d == TARGET


def main():
    # ── 刀O（e0229o）：doo 勘误+合入链伪码批（10 调用） ─────────────────────
    _, o = load("o")
    o_res = results_of(o)
    check("O:调用数=10", len(o_res) == 10, len(o_res))
    check("O:subject 全钉", all(subject_ok(nr) for _, nr in o_res))
    o_by = {}
    for call, nr in o_res:
        key = call["args"].get("procedure") or call["args"].get("address")
        o_by[key] = nr
    # doo 写体：版本 (param_2!=0)+7 与 v>3/>5/>6 分段门
    p = pseudo(o_by["0x6f75b530"])
    check("O:6f75b530=版本(param_2!=0)+7", "(param_2 != 0) + 7" in p)
    check("O:6f75b530=0x188 步长", "0x188" in p)
    check("O:6f75b530=旗标 0x400 门", "0x400" in p)
    check("O:6f75b530=CDataStore 写原语族", "FUN_6f04e110" in p and "FUN_6f04e230" in p)
    # doo 读体：tag 门+四段版本门+vt+0x60 虚调
    p = pseudo(o_by["0x6f7567e0"])
    check("O:6f7567e0=4B tag 门", "CliffModelHash" in p and "iVar5 < 4" in p)
    check("O:6f7567e0=v>5 读字节门", "5 < local_14" in p)
    check("O:6f7567e0=vt+0x60 行虚调", "+ 0x60" in p)
    # 回调双支
    p = pseudo(o_by["0x6f75e870"])
    check("O:6f75e870=EDX≠0→6f75b530/=0→6f7567e0", "FUN_6f75b530" in p and "FUN_6f7567e0" in p)
    # 记录头解析体：0x418 步进+vt+0x1c 尾钩
    p = pseudo(o_by["0x6f6d8950"])
    check("O:6f6d8950=0x418 步进", "0x418" in p)
    check("O:6f6d8950=尾 vt+0x1c 钩子", "+ 0x1c" in p)
    # 修改条目体：vt+0x14 门+switch type+vt+0x20 钩子
    p = pseudo(o_by["0x6f6d7c30"])
    check("O:6f6d7c30=vt+0x14 门", "+ 0x14" in p)
    check("O:6f6d7c30=switch type", "case 3" in p)
    check("O:6f6d7c30=尾 vt+0x20 钩子", "+ 0x20" in p)
    # vtable dump：9 槽后接 ASCII 字段名
    vt = o_by["0x6fa528a0"]["normalized_result"]
    b = bytes.fromhex(vt["bytes_hex"])
    check("O:vtable 168B complete", vt["complete"] and len(b) == 168)
    slots = [int.from_bytes(b[i : i + 4], "little") for i in range(0, 0x24, 4)]
    check("O:vt+0x14=0x6f699550", slots[5] == 0x6F699550, hex(slots[5]))
    check("O:vt+0x1c=0x6f696320", slots[7] == 0x6F696320, hex(slots[7]))
    check("O:vt+0x20=0x6f696310", slots[8] == 0x6F696310, hex(slots[8]))
    check("O:vtable 后接 UberTip 串区", b"UberTip" in b and b"OrderOff" in b)
    # 辅库追加体：CWEDatabase 辅数组 stride 0x108+选择器调用
    p = pseudo(o_by["0x6f6c5900"])
    check("O:6f6c5900=辅数组 stride 0x108", "0x108" in p and "FUN_6f17c020" in p)
    # profile 装载体：CWEDatabaseCustom vt+旗标组
    p = pseudo(o_by["0x6f6c0790"])
    check("O:6f6c0790=CWEDatabaseCustom::vftable", "CWEDatabaseCustom::vftable" in p)
    # 字段注册体：stride 0x6c+accessor ctor
    p = pseudo(o_by["0x6f6c5880"])
    check("O:6f6c5880=字段数组 stride 0x6c", "0x6c" in p and "FUN_6f6ce7d0" in p)
    # int→float 位型构造
    p = pseudo(o_by["0x6f053b90"])
    check("O:6f053b90=float 位型构造(0x9e)", "0x9e" in p and "0x800000" in p)

    # ── 刀P（e0229p）：虚槽三体+CUnitDB ctor+旗标汇编（8 调用） ────────────
    _, pr = load("p")
    pr_res = results_of(pr)
    check("P:调用数=8", len(pr_res) == 8, len(pr_res))
    check("P:subject 全钉", all(subject_ok(nr) for _, nr in pr_res))
    pr_by = {}
    for call, nr in pr_res:
        key = call["args"].get("procedure") or call["args"].get("address")
        pr_by[key] = nr
    def _stub(name):
        return pseudo(pr_by[name]).replace("\r\n", "\n").strip() == f"void FUN_{name[2:]}(void)\n\n{{\n  return;\n}}"

    check("P:vt+0x1c=空桩", _stub("0x6f696320"))
    check("P:vt+0x20=空桩", _stub("0x6f696310"))
    check("P:vt+0x14=return 0", "return 0" in pseudo(pr_by["0x6f699550"]))
    p = pseudo(pr_by["0x6f6c0380"])
    check("P:CUnitDB ctor=UnitUI+四辅", '"Units\\\\UnitUI"' in p and '"Units\\\\UnitWeapons"' in p)
    check("P:字段表循环 0x42 项", "0x42" in p and "PTR_DAT_6fa50f98" in p)
    ptr = pr_by["0x6fa50f98"]["normalized_result"]
    check("P:表首指针=0x6f98091c", bytes.fromhex(ptr["bytes_hex"]) == bytes.fromhex("1c09986f"))
    asm = pseudo(pr_by["0x6f6c5900"])
    check("P:6f6c5900 选择器调用=XOR EDX,EDX", "XOR EDX, EDX" in asm and "CALL 0x6f17c020" in asm)
    asm = pseudo(pr_by["0x6f6c0670"])
    check("P:6f6c0670 选择器调用=XOR EDX,EDX", "XOR EDX, EDX" in asm and "CALL 0x6f17c020" in asm)

    # ── 刀Q（e0229q）：基 init+工厂+callers+xref（6 调用） ──────────────────
    _, q = load("q")
    q_res = results_of(q)
    check("Q:调用数=6", len(q_res) == 6, len(q_res))
    check("Q:subject 全钉", all(subject_ok(nr) for _, nr in q_res))
    q_by = {}
    for call, nr in q_res:
        key = call["args"].get("procedure") or call["args"].get("address")
        q_by[key] = nr
    p = pseudo(q_by["0x6f6bf790"])
    check("Q:6f6bf790=CCustomObjectData 基 init", "CCustomObjectData::vftable" in p)
    p = pseudo(q_by["0x6f6955f0"])
    check("Q:工厂七 case+CCustomUnitData vt", "CCustomUnitData::vftable" in p and "CCustomUpgradeData::vftable" in p)
    check("Q:工厂尾=.wts 装载+94b0/31f0", "FUN_6f6d7e70" in p and "FUN_6f6c94b0" in p and "FUN_6f6c31f0" in p)
    check("Q:6f6958a0 callers={0x6f68b6d0}", q_by["0x6f6958a0"]["normalized_result"] == ["0x6f68b6d0"])
    check("Q:错误串唯一引用=0x6f64e9ca", q_by["0x6fa4aec4"]["normalized_result"] == ["0x6f64e9ca"])
    tbl = q_by["0x6fa50f98"]["normalized_result"]
    b = bytes.fromhex(tbl["bytes_hex"])
    ptrs = [int.from_bytes(b[i : i + 4], "little") for i in range(0, len(b), 4)]
    check("Q:66 指针表", len(ptrs) == 66, len(ptrs))

    # ── 刀R（e0229r）：字段名簇+归属（8 调用） ──────────────────────────────
    _, rr = load("r")
    rr_res = results_of(rr)
    check("R:调用数=8", len(rr_res) == 8, len(rr_res))
    check("R:subject 全钉", all(subject_ok(nr) for _, nr in rr_res))
    rr_by = {}
    for call, nr in rr_res:
        key = call["args"].get("procedure") or call["args"].get("address")
        rr_by[key] = nr
    r1 = rr_by["0x6f64e9ca"]["normalized_result"]
    check("R:错误站∈FUN_6f64e810", r1["found"] and r1["procedure"]["address"] == "0x6f64e810")
    r2 = rr_by["0x6f68b6d0"]["normalized_result"]
    check("R:caller 站=独立函数 FUN_6f68b6d0", r2["found"] and r2["procedure"]["address"] == "0x6f68b6d0")

    # ── 刀S（e0229s）：查询体全文（4 调用） ────────────────────────────────
    _, s = load("s")
    s_res = results_of(s)
    check("S:调用数=4", len(s_res) == 4, len(s_res))
    check("S:subject 全钉", all(subject_ok(nr) for _, nr in s_res))
    s_by = {}
    for call, nr in s_res:
        s_by[call["args"].get("procedure")] = nr
    p = pseudo(s_by["0x6f64e810"])
    check("S:6f64e810=五槽查行族", p.count("FUN_6f691890") >= 8, p.count("FUN_6f691890"))
    check("S:missing from SLKs 告警", "missing from SLKs" in p)
    check("S:UI 缺=致命门", "missing required UI data - not valid in game" in p)
    check("S:缓存哈希表 DAT_6fbec48c", "DAT_6fbec48c" in p)
    p = pseudo(s_by["0x6f68b6d0"])
    check("S:六库编排器=六连 FUN_6f6958a0", p.count("FUN_6f6958a0") == 6, p.count("FUN_6f6958a0"))
    check("S:item 尾=FUN_6f6e5ca0", "FUN_6f6e5ca0" in p)

    # ── 刀T（e0229t）：施加入口（4 调用） ─────────────────────────────────
    _, t = load("t")
    t_res = results_of(t)
    check("T:调用数=4", len(t_res) == 4, len(t_res))
    check("T:subject 全钉", all(subject_ok(nr) for _, nr in t_res))
    t_by = {}
    for call, nr in t_res:
        t_by[call["args"].get("procedure")] = nr
    p = pseudo(t_by["0x6f6e5ca0"])
    check("T:6f6e5ca0=双数组(+0xc/+0x1c)步进 0x18", "0xc" in p and "0x1c" in p and "0x18" in p)
    check("T:在库门 FUN_6f6d5740 双相", p.count("FUN_6f6d5740") == 2)
    check("T:phase 双旗标 FUN_6f6c5990(,0)/(,1)", "FUN_6f6c5990(&local_54,0)" in p and "FUN_6f6c5990(&local_54,1)" in p)
    p = pseudo(t_by["0x6f691890"])
    check("T:6f691890=行存在性查(FUN_6f6961c0)", "FUN_6f6961c0" in p)
    p = pseudo(t_by["0x6f6996d0"])
    check("T:6f6996d0=+0x158 域生产体", "0x158" in p)

    # ── 刀U（e0229u）：施加核心（4 调用） ─────────────────────────────────
    _, u = load("u")
    u_res = results_of(u)
    check("U:调用数=4", len(u_res) == 4, len(u_res))
    check("U:subject 全钉", all(subject_ok(nr) for _, nr in u_res))
    u_by = {}
    for call, nr in u_res:
        u_by[call["args"].get("procedure")] = nr
    p = pseudo(u_by["0x6f6c5990"])
    check("U:phase0=LookupPropId(+0)", "param_2 == 0" in p and "LookupPropId" in p)
    check("U:phase1=FUN_6f6cb5e0(+4)", "FUN_6f6cb5e0(param_1[1],1)" in p)
    check("U:miss=扩容尾插(FUN_6f6dc120)", "FUN_6f6dc120" in p)
    check("U:6f6e5ca0 callers 仅 0x6f68b6d0", u_by["0x6f6e5ca0"]["normalized_result"] == ["0x6f68b6d0"])
    p = pseudo(u_by["0x6f6cb5e0"])
    check("U:6f6cb5e0=数组 B +4 键线性扫", "0x1c" in p and "+ 4 +" in p)

    # ── 刀V（e0229v）：fourCC 负证据+行查（4 调用） ────────────────────────
    _, v = load("v")
    v_res = results_of(v)
    check("V:调用数=4", len(v_res) == 4, len(v_res))
    check("V:subject 全钉", all(subject_ok(nr) for _, nr in v_res))
    v_by = {}
    for call, nr in v_res:
        key = call["args"].get("pattern") or call["args"].get("procedure")
        v_by[key] = nr
    for pat in ("7568706d", "756d7673"):
        m = v_by[pat]["normalized_result"]
        check(f"V:{pat} 全镜像零命中", m["matches"] == [] and m["complete"] and m["searched"]["bytes"] == 13456956)
    p = pseudo(v_by["0x6f6961c0"])
    check("V:6f6961c0=行存在性双门", "FUN_6f6c9dd0" in p and "FUN_6f6ddbc0" in p)
    p = pseudo(v_by["0x6f68ec90"])
    check("V:6f68ec90=TLS 惰性库槽(+0x10→+0x30)", "0x30" in p and "0x10" in p)

    # ── 刀W（e0229w）：MetaData 装载器（2 调用） ──────────────────────────
    _, w = load("w")
    w_res = results_of(w)
    check("W:调用数=2", len(w_res) == 2, len(w_res))
    check("W:subject 全钉", all(subject_ok(nr) for _, nr in w_res))
    w_by = {}
    for call, nr in w_res:
        w_by[call["tool"]] = nr
    tf = w_by["trace_feature"]["normalized_result"]
    names = {m["value"]: m["address"] for m in tf["matches"]}
    check("W:九 MetaData 基名", len(names) == 9 and "Units\\UnitMetaData" in names, sorted(names))
    for tgt, loader in [
        ("Units\\UnitMetaData", "0x6f6c0460"),
        ("Units\\AbilityMetaData", "0x6f6bf480"),
        ("Units\\AbilityBuffMetaData", "0x6f6bf580"),
        ("Units\\DestructableMetaData", "0x6f6bf8d0"),
        ("Doodads\\DoodadMetaData", "0x6f6bfa70"),
        ("Units\\UpgradeMetaData", "0x6f6c05f0"),
        ("Units\\UpgradeEffectMetaData", "0x6f6c0560"),
        ("Units\\MiscMetaData", "0x6f6bfb60"),
        ("UI\\SkinMetaData", "0x6f6bfde0"),
    ]:
        refs = [r for r in tf["references"] if r["target_address"] == names[tgt]]
        ok = len(refs) == 1 and refs[0]["containing_procedure"]["procedure"]["address"] == loader
        check(f"W:{tgt}←{loader} 恰一引用", ok)

    print(f"\n=== 断言 {PASS}/{PASS + FAIL} ===")
    if FAIL:
        sys.exit(1)


if __name__ == "__main__":
    main()
