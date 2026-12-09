# -*- coding: utf-8 -*-
"""E-0279c 执行台①（AUDIO-EV3）：AnimLookups 哈希表桶链第二节点——真 FUN_6f008d30 表＋真 FUN_6f32f2c0 装载
＋真查询 FUN_6f3329f0＋真消费端 FUN_6f33b210。

两段：
  A 合成最小例（每例新建台）：同桶异哈希双节点／重复码（LIFO）／同桶未中／不同桶／扩容；
  B 真档全量：AnimLookups.slk 613 行全装（1 重复码 ALSD）——612 独立码逐一经真消费端对拍真档「末行标签」、
    桶链走查与真查询体交叉核、扩容（FUN_6f327470 重哈希次数＋终态掩码）、类别门六档（DAT_6fb694a4：0x7f/0x08/0x18/0x48/0x9f/0xff）。
口径：查询体 FUN_6f3329f0 的哈希是第一栈参（mov edx,[ebp+8]）；合成例码首字母取 'D'（不落 F/A/M/K 类别门）。
类别门（FUN_6f33b210 首字）：F 需 bit4、A 需 bit7 置位（jns＝bit7 清即拒）、M/K 需 bit6。
桩面＝公共台架（e0279c_bench_common）；无本段专有桩。预期值＝真档语料／独立参考实现（key4），不取自本台输出。
"""
import os
import sys
from collections import Counter

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import e0279c_bench_common as C  # noqa: E402

GROW = 0x6F327470  # FUN_6f327470（grow/rehash：新桶数＝2×(mask+1)）
FIND = 0x6F3329F0
KEY_AUX = 0x6FBE61E0  # FUN_6f33b210 调查询体的第二栈参（E-0129⑨：DAT_6fbe61e0 表）


def _fresh():
    m = C.make_machine(cat=0x7F)
    C.init_animlookups(m)
    return m


def _count_grow(m):
    hits = [0]
    m.add_site_hook(GROW, lambda mm: hits.__setitem__(0, hits[0] + 1))
    return hits


def _find(m, k):
    return m.call(FIND, args=(k, KEY_AUX), ecx=C.TABLE_HOST)[0]


def bench_synthetic(check, w):
    out = {}
    # A1 同桶异哈希双节点：DAAA(0x44414141)&3=1、DACA(0x44414341)&3=1
    m = _fresh()
    g = _count_grow(m)
    C.load_table(m, [("DAAA", "L_DAAA"), ("DACA", "L_DACA")])
    cap = C.LabelCapture(m)
    mask, chains, hashes, labels = C.walk_table(m)
    lens = [len(x) for x in chains]
    check("b1:A1-two-nodes-one-bucket",
          mask == 3 and lens == [0, 2, 0, 0] and g[0] == 0 and
          cap.probe("DAAA") == "L_DAAA" and cap.probe("DACA") == "L_DACA",
          "%s %s %s" % (mask, lens, cap.labels))
    # 走查序＝链序：后插者在链头（vt[1] 0x6f32c230 头插）
    chain_hashes = [hashes[h] for h in chains[1]]
    check("b1:A1-chain-head-is-last-inserted", chain_hashes == [C.key4("DACA"), C.key4("DAAA")], str(chain_hashes))
    # 真查询体：返回句柄＝走查链上首个同哈希节点
    for k in ("DAAA", "DACA", "DAAB"):
        eax = _find(m, C.key4(k))
        want = next((h for h in chains[C.key4(k) & mask] if hashes[h] == C.key4(k)), 0)
        check("b1:A1-find-%s" % k, eax == want, "eax=%x want=%x" % (eax, want))
    check("b1:A1-find-miss-other-bucket", _find(m, C.key4("DZZZ")) == 0)

    # A2 重复码（真档 ALSD 形）：装载器不查重、逐行头插 ⇒ 查询取链上首个＝末行（LIFO）
    m = _fresh()
    C.load_table(m, [("DAAA", "L1"), ("DACA", "L2"), ("DAAA", "L3")])
    cap = C.LabelCapture(m)
    mask, chains, hashes, labels = C.walk_table(m)
    got = cap.probe("DAAA")
    check("b1:A2-dup-lifo",
          len(chains[1]) == 3 and got == "L3" and [labels[h] for h in chains[1]] == ["L3", "L2", "L1"] and
          cap.probe("DACA") == "L2", "%s %s" % ([labels[h] for h in chains[1]], got))
    # A3 同桶未中：DAAE(0x44414145&3=1) 与 DAAA/DACA 同桶但哈希不同 ⇒ 消费端被调用而未送达
    res = cap.probe("DAAE")
    check("b1:A3-same-bucket-miss", res is None and cap.hits[0] == 1 and
          (C.key4("DAAE") & 3) == (C.key4("DAAA") & 3), str(res))

    # A4 不同桶：DAAA(桶1) 与 DAAC(0x44414143&3=3)
    m = _fresh()
    C.load_table(m, [("DAAA", "L_DAAA"), ("DAAC", "L_DAAC")])
    cap = C.LabelCapture(m)
    mask, chains, hashes, labels = C.walk_table(m)
    check("b1:A4-distinct-buckets",
          [len(chains[1]), len(chains[3])] == [1, 1] and cap.probe("DAAA") == "L_DAAA" and cap.probe("DAAC") == "L_DAAC",
          str([len(x) for x in chains]))

    # A5 扩容：4 桶起步（惰建 mask=3），200 行触发 FUN_6f327470；终态桶数＝2 的幂
    m = _fresh()
    g = _count_grow(m)
    C.load_table(m, [("%04d" % i, "L%d" % i) for i in range(200)])
    mask, chains, hashes, labels = C.walk_table(m)
    total = sum(len(x) for x in chains)
    cap = C.LabelCapture(m)
    sample = [cap.probe(c) for c in ("0000", "0057", "0123", "0199")]
    maxchain = max(len(x) for x in chains)
    check("b1:A5-grow",
          len(chains) == mask + 1 and (mask + 1) & mask == 0 and total == 200 and g[0] >= 1 and
          sample == ["L0", "L57", "L123", "L199"],
          "mask=%d grows=%d total=%d maxchain=%d sample=%s" % (mask, g[0], total, maxchain, sample))
    out["A5"] = (mask, g[0], total, maxchain)
    w("执行台①A 合成最小例（每例新建台；真 6f008b70/6f008d30/6f32f2c0/6f3329f0/6f33b210）：")
    w("  A1 同桶异哈希（DAAA/DACA 键&3 皆 1）：链长 [0,2,0,0]、链头＝后插者；真查询体返链上首个同哈希节点；异桶未中返 0")
    w("  A2 重复码三行（DAAA,DACA,DAAA）：链=[L3,L2,L1]、DAAA→L3（末行胜＝LIFO）；A3 同桶异哈希未中（DAAE）：消费端被调用零送达")
    w("  A4 不同桶各 1；A5 200 行：扩容 %d 次、终态 mask=%d（%d 桶）、最深链 %d" % (out["A5"][1], out["A5"][0], out["A5"][0] + 1, out["A5"][3]))
    return out


def bench_real(check, w, rows, last_label, distinct_codes):
    """rows=真档行序 (code,label)；last_label=code→末行标签；distinct_codes=612 独立码（升序）。"""
    def gated(letters):
        return [c for c in distinct_codes if c[0] in letters]

    m = _fresh()
    g = _count_grow(m)
    C.load_table(m, rows)
    mask, chains, hashes, labels = C.walk_table(m)
    total = sum(len(x) for x in chains)
    depth = Counter(len(x) for x in chains)
    # 走查编码自检：节点数＝装载行数；哈希多重集＝各行码键
    file_keys = Counter(C.key4(c) for c, _ in rows)
    walk_keys = Counter(hashes.values())
    check("b1:B-walk-total", total == len(rows), "%d vs %d" % (total, len(rows)))
    check("b1:B-walk-hash-multiset", walk_keys == file_keys, "%s" % (walk_keys - file_keys))
    lab_by_key = {}
    for c, lab in rows:
        lab_by_key.setdefault(C.key4(c), set()).add(lab)
    bad = sum(1 for h, hs in hashes.items() if labels[h] not in lab_by_key.get(hs, set()))
    check("b1:B-walk-labels", bad == 0, str(bad))
    # 真查询体交叉核：每个独立码的真查询返回＝走查链上首个同哈希节点
    mismatch = 0
    for c in distinct_codes:
        k = C.key4(c)
        want = next((h for h in chains[k & mask] if hashes[h] == k), 0)
        if _find(m, k) != want:
            mismatch += 1
    check("b1:B-find-crosscheck", mismatch == 0, str(mismatch))
    cap = C.LabelCapture(m)
    rejected = {}
    for cat in (0x7F, 0x08, 0x18, 0x48, 0x9F, 0xFF):
        m.w32(C.CAT_WORD, cat)
        rejected[cat] = [c for c in distinct_codes if cap.probe(c) is None]
    check("b1:B-init-mask-rejects-A", rejected[0x7F] == gated("A"), str(len(rejected[0x7F])))
    check("b1:B-gate-bit3only", rejected[0x08] == gated("FAKM"), str(len(rejected[0x08])))
    check("b1:B-gate-0x18", rejected[0x18] == gated("AMK"), str(len(rejected[0x18])))
    check("b1:B-gate-0x48", rejected[0x48] == gated("FA"), str(len(rejected[0x48])))
    check("b1:B-gate-0x9f", rejected[0x9F] == gated("MK"), str(len(rejected[0x9F])))
    check("b1:B-gate-0xff", rejected[0xFF] == [], str(rejected[0xFF][:5]))
    # 全量对拍：全开位字下 612 独立码全部送达「末行标签」
    m.w32(C.CAT_WORD, 0xFF)
    wrong = [(c, cap.labels, last_label[c]) for c in distinct_codes if cap.probe(c) != last_label[c]]
    check("b1:B-all-612-last-row", wrong == [], str(wrong[:5]))
    dup = sorted(c for c, n in Counter(c for c, _ in rows).items() if n > 1)
    first_label = {}
    for c, lab in rows:
        first_label.setdefault(c, lab)
    check("b1:B-dup-code-alld", dup == ["ALSD"] and first_label["ALSD"] != last_label["ALSD"], str(dup))
    w("执行台①B 真档全量（AnimLookups.slk %d 行经真 FUN_6f32f2c0 装入真表）：" % len(rows))
    w("  扩容 %d 次→终态 mask=0x%x（%d 桶＝0x1fff 上限）；节点 %d；链深分布 %s；最深链 %d（≥2 节点桶 %d 个）" % (
        g[0], mask, mask + 1, total, sorted(depth.items()), max(depth),
        sum(v for k, v in depth.items() if k >= 2)))
    w("  走查编码自检：节点数＝行数、哈希多重集＝码键多重集、逐节点标签∈该键真档标签集；真查询体 612 码返回＝走查链首同哈希节点")
    w("  重复码 %s：查询→末行标签 %r（首行标签 %r 留在链第二节点）" % (
        dup, last_label[dup[0]] if dup else None, first_label[dup[0]] if dup else None))
    w("  码首字母分布 %s；类别门拒码数：0x7f=%d(A) 0x08=%d(F/A/M/K) 0x18=%d(A/M/K) 0x48=%d(F/A) 0x9f=%d(M/K) 0xff=%d" % (
        sorted(Counter(c[0] for c in distinct_codes).items()), len(rejected[0x7F]), len(rejected[0x08]),
        len(rejected[0x18]), len(rejected[0x48]), len(rejected[0x9F]), len(rejected[0xFF])))
    return {"mask": mask, "grows": g[0], "total": total, "depth": dict(depth)}
