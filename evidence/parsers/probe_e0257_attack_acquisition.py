"""Read the classic acquisition circle, task handoff and attack target notices."""

import argparse
import hashlib
import sys

import capstone

from probe_e0257_attack_order_dispatch import IDENTITIES, INSTALL, ROOT, Image


SUMMARY = ROOT / "evidence/summaries/e0257-attack-acquisition.txt"

QUERY_SELECTORS = {0x0a: 0x6f661173, 0x11: 0x6f661286, 0x1f: 0x6f6613de}
EVENT_SELECTORS = (
    (0xd0148, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47cfce),
    (0xd0149, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47cfae),
    (0xd014c, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47cfde),
    (0xd014d, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47cfbe),
    (0xd0163, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47cf83),
    (0xd016a, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47cfa0),
    (0xd0198, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47d113),
    (0xd01a0, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47d113),
    (0xd01a2, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47d07e),
    (0xd01a4, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47d053),
    (0xd01af, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47d035),
    (0xd01b2, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47d0d3),
    (0xd01c1, 0xd0148, 0x6f47d1c8, 0x6f47d150, 0x6f47d08d),
    (0xd016b, 0xd0161, 0x6f5e0704, 0x6f5e068c, 0x6f5e0499),
    (0xd016c, 0xd0161, 0x6f5e0704, 0x6f5e068c, 0x6f5e04ac),
    (0xd0196, 0xd0161, 0x6f5e0704, 0x6f5e068c, 0x6f5e0579),
    (0xd0198, 0xd0161, 0x6f5e0704, 0x6f5e068c, 0x6f5e0587),
    (0xd0148, 0xd0146, 0x6f67304c, 0x6f672fe8, 0x6f672f30),
    (0xd014c, 0xd0146, 0x6f67304c, 0x6f672fe8, 0x6f672f41),
)
DATA_WORDS = (
    ("Widget target notice code", 0x6fa4a600, 0xd01a4),
    ("CUnit event send virtual slot", 0x6fa4a714, 0x6f0562e0),
    ("CUnit death predicate virtual slot", 0x6fa4a840, 0x6f671fc0),
    ("Attack acquisition activation timeout 0.01 seconds", 0x6fb5939c, 0x3c23d70a),
)

# Half-open instruction spans in the hash-pinned Game.dll.
WINDOWS = (
    ("Acquisition query call", 0x6f4767ed, 0x6f476828),
    ("Radius and center selector", 0x6f661173, 0x6f661191),
    ("Alliance selector", 0x6f661286, 0x6f6612a5),
    ("Player alliance mask getter", 0x6f1c3310, 0x6f1c332e),
    ("Exclusion mask assembly", 0x6f66140a, 0x6f661447),
    ("Radius query handoff", 0x6f661aea, 0x6f661b0a),
    ("Source collision radius", 0x6f03ca57, 0x6f03ca92),
    ("Provider query dispatch", 0x6f042050, 0x6f0420a2),
    ("Provider coordinate scaling", 0x6f03f9d4, 0x6f03fa57),
    ("Quantize and traverse bounds", 0x6f03fb2e, 0x6f03fbb2),
    ("Provider radius test and callback order", 0x6f03fbd0, 0x6f03fc56),
    ("Bucket index and increasing loop bounds", 0x6f041e71, 0x6f041ed9),
    ("Bucket membership, masks and query serial", 0x6f041d6f, 0x6f041e1f),
    ("Append the candidate record", 0x6f041b46, 0x6f041b60),
    ("Unsigned score and distance selection", 0x6f4764c8, 0x6f47653f),
    ("Score prefix, weapon and current target", 0x6f4801d5, 0x6f48033d),
    ("Score rejection and normal return", 0x6f4809be, 0x6f4809fb),
    ("Save current mode and optional owner position", 0x6f476dfa, 0x6f476e6a),
    ("Construct and push mode task", 0x6f6750ff, 0x6f675112),
    ("Mode task ID and payload", 0x6f66c51e, 0x6f66c539),
    ("Copy old task handle to new predecessor", 0x6f6747c0, 0x6f6747ce),
    ("Update owner top handle", 0x6f674780, 0x6f67478d),
    ("Apply mode task payload", 0x6f67a7a0, 0x6f67a7b6),
    ("Pop attack and chase tasks", 0x6f479a60, 0x6f479aed),
    ("Finish when movement revalidation fails", 0x6f47bc11, 0x6f47bc38),
    ("Finish snapshot gate", 0x6f47fbb0, 0x6f47fc2c),
    ("Finish redispatch and optional point task", 0x6f47fd2b, 0x6f47fd67),
    ("Dispatch from current top", 0x6f660800, 0x6f66088d),
    ("Move notices enter separate handlers", 0x6f5e0579, 0x6f5e0595),
    ("Ordinary completed movement cleanup", 0x6f5e5a18, 0x6f5e5a39),
    ("Completed movement target enumeration and order submission", 0x6f5e5b1d, 0x6f5e5b65),
    ("Completed movement pops task and dispatches mode", 0x6f5ddcb5, 0x6f5ddce3),
    ("Movement task allowlist and redispatch", 0x6f5dd185, 0x6f5dd211),
    ("Target notice dispatch arms", 0x6f47d053, 0x6f47d08d),
    ("Target notice listener registration", 0x6f6356a0, 0x6f6356c8),
    ("Owner notice listener registration", 0x6f672a90, 0x6f672ab8),
    ("Register target and owner notices when binding attack", 0x6f480f15, 0x6f480f5d),
    ("Unregister target and owner notices when clearing attack", 0x6f47a7f1, 0x6f47a81d),
    ("Death flag and target notice call in ordinary unit death", 0x6f65c4b2, 0x6f65c506),
    ("Widget target notice payload and virtual dispatch", 0x6f633909, 0x6f63395f),
    ("CUnit death predicate", 0x6f671fc0, 0x6f671fca),
    ("Attack target rejection and error return", 0x6f4791ef, 0x6f479214),
    ("Attack target rejection code", 0x6f4793ac, 0x6f4793c5),
    ("Target notice resolution, revalidation and finish", 0x6f47dd1d, 0x6f47deaf),
    ("Owner change finish with passive alliance", 0x6f47da5d, 0x6f47db15),
    ("Owner flag set and clear arms", 0x6f672f30, 0x6f672f52),
    ("Resolve snapshot coordinates and clear finish flag", 0x6f47fc2c, 0x6f47fcc1),
    ("Dispatch snapshot point task to movement", 0x6f5e04ac, 0x6f5e04bf),
    ("Initialize zero for attack delay comparison", 0x6f001a30, 0x6f001a3c),
    ("Push ordinary point order and choose initial mode", 0x6f47d613, 0x6f47d6e1),
    ("Push automatic target tasks for mode 1 and other modes", 0x6f476eda, 0x6f476f72),
    ("Dispatch attack delay task", 0x6f47cf83, 0x6f47cf91),
    ("Dispatch attack cooldown wait task", 0x6f47cfa0, 0x6f47cfae),
    ("Dispatch attack delay timer event", 0x6f47d035, 0x6f47d043),
    ("Dispatch attack cooldown timer event", 0x6f47d0d3, 0x6f47d0e1),
    ("Attack bind stops dispatch when entering startup", 0x6f480ee7, 0x6f480f15),
    ("Attack cooldown wait", 0x6f480f80, 0x6f480ffb),
    ("Arm the attack cooldown timer", 0x6f47f9da, 0x6f47f9f3),
    ("Pop attack cooldown wait on timer event", 0x6f47cc86, 0x6f47ccbb),
    ("Arm attack delay and stop dispatch", 0x6f481350, 0x6f4813c6),
    ("Pop attack delay on timer event", 0x6f47dca0, 0x6f47dcc5),
    ("Point range gate depends on dispatch argument", 0x6f5e24b3, 0x6f5e2510),
    ("Point task holds the top and registers active movement", 0x6f5e2664, 0x6f5e26a2),
    ("Attack initialization sets its pending flag", 0x6f47bc9f, 0x6f47bcb4),
    ("Attack initialization schedules its random one-shot", 0x6f47bd28, 0x6f47bd8c),
    ("Engine stream real factor", 0x6f675f70, 0x6f675fd7),
    ("Real factor uses 23 random bits", 0x6f8806a0, 0x6f8806e1),
    ("Acquisition dispatch toggle inputs", 0x6f47cfae, 0x6f47cfee),
    ("Acquisition owner suppression flag getter", 0x6f67a030, 0x6f67a03a),
    ("Acquisition activation owner gate", 0x6f4815f0, 0x6f48161c),
    ("Acquisition activation releases prior attack state", 0x6f47ec70, 0x6f47ec91),
    ("Acquisition activation schedules a short one-shot", 0x6f47f8d0, 0x6f47f920),
    ("Acquisition deactivation owner gate", 0x6f47cc20, 0x6f47cc54),
    ("Acquisition deactivation keeps the initial pending timer", 0x6f47fb30, 0x6f47fb4c),
    ("First acquisition clears the pending flag before checking activation", 0x6f4768e8, 0x6f476963),
)


def render():
    lines = ["E-0257 supplements 9-12: acquisition, attack target notices, task redispatch and initial polling. Static PE, no process execution."]
    checked = 0

    def check(label, actual, expected):
        nonlocal checked
        if actual != expected:
            raise ValueError(f"{label}: got {actual!r}, expected {expected!r}")
        checked += 1

    for name, expected in IDENTITIES.items():
        data = (INSTALL / name).read_bytes()
        sha = hashlib.sha256(data).hexdigest()
        check(name, sha, expected)
        lines.append(f"{name} sha256={sha}")
        if name == "Game.dll":
            image = Image(data)

    lines.extend(("", f"Capstone {capstone.__version__}", "", "Query and event selectors"))
    for key, expected in QUERY_SELECTORS.items():
        target = image.dword(0x6f661bf0 + key * 4)
        check(f"query {key:#x}", target, expected)
        lines.append(f"query {key:#04x} -> {target:#010x}")

    for key, base, selectors, jumps, expected in EVENT_SELECTORS:
        selector = image.read(selectors + key - base, 1)[0]
        target = image.dword(jumps + selector * 4)
        check(f"table {selectors:#x} event {key:#x}", target, expected)
        lines.append(f"table {selectors:#010x} event {key:#07x} -> {target:#010x}")

    lines.append("\nData words")
    for label, address, expected in DATA_WORDS:
        value = image.dword(address)
        check(label, value, expected)
        lines.append(f"{address:#010x} {label} = {value:#010x}")

    decoder = capstone.Cs(capstone.CS_ARCH_X86, capstone.CS_MODE_32)
    for label, start, end in WINDOWS:
        code = image.read(start, end - start)
        instructions = list(decoder.disasm(code, start))
        check(label, sum(insn.size for insn in instructions), len(code))
        sha = hashlib.sha256(code).hexdigest()
        lines.append(f"\n{label} [{start:#010x},{end:#010x}) sha256={sha}")
        for insn in instructions:
            lines.append(f"  {insn.address:08x}  {insn.bytes.hex():22}  {insn.mnemonic:7} {insn.op_str}".rstrip())

    lines.extend(("", f"PASS={checked} FAIL=0", ""))
    return "\n".join(lines).encode("utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--check", action="store_true")
    args = parser.parse_args()

    try:
        result = render()
        if args.write:
            SUMMARY.write_bytes(result)
        elif SUMMARY.read_bytes() != result:
            raise ValueError(f"{SUMMARY.name} differs from the parsed bytes")
    except (OSError, ValueError) as error:
        print(error, file=sys.stderr)
        return 1

    print(result.splitlines()[-1].decode(), f"sha256={hashlib.sha256(result).hexdigest()}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
