#!/usr/bin/env python3
"""Cross-check E-0342 start records against archived REA results and PE bytes."""

import argparse
import hashlib
import json
from pathlib import Path
import runpy
import struct


ROOT = Path(__file__).resolve().parents[2]
EVIDENCE = ROOT / "evidence"
OUT = EVIDENCE / "summaries/e0342-start-records.txt"
SUBJECT = "e04d1716603c075eb0c8e1e21cf1093a664adc5249efab396bfa08d7b09d0c3a"
ARCHIVES = (
    ("e0342-start-builders.json", "out-20261226084354-probe_e0345-gkmu.json"),
    ("e0342-start-router.json", "out-20261226084658-probe_e0345l-yv7j.json"),
)

# Instruction spans start at documented instruction boundaries in Game.dll.
STATIONS = (
    (0x6F85081D, "6a1be83cc3ffff", "wrapper passes type 0x1b"),
    (0x6F84CBE8, "8b550c8d4dd4e81d24ffff", "0x1b passes source pointer to 6f83f010"),
    (0x6F83F010, "56ff328bf1e8b6f180ff8bc65ec3", "one dword from [edx]"),
    (0x6F04E213, "89040a8bc683461004", "write dword and advance by 4"),
    (0x6F84CBF9, "ff7508e8af3e0000", "forward type to 6f850ab0"),
    (0x6F850AF3, "6a1450ba18000000e8d06d80ff", "post 0x14-byte payload to slot 0x18"),
    (0x6F850533, "6a10e886bcffff", "wrapper passes type 0x10"),
    (0x6F84C248, "8b550c8d4dd4e81d2cffff", "0x10 passes source pointer to 6f83ee70"),
    (0x6F84C259, "ff7508e84f480000", "0x10 forwards type to the same dispatcher"),
    (0x6F8607B3, "6a01ff92a0000000", "op 0x04 calls provider slot 40 with kind 1"),
    (0x6FA67524, "b005856f", "LOOP slot 40 is 6f8505b0"),
    (0x6F850633, "6a15e846bdffff", "LOOP slot 40 wraps record 0x15"),
    (0x6F84C419, "ff7508e88f460000", "0x15 forwards type to the same dispatcher"),
    (0x6F3108C4, "6a018d4b088883dc020000e86c1e0000", "0x15 callback requests state 1"),
    (0x6F85F92C, "6a01e87d0bffff", "op 0x02 calls 0x10 wrapper with kind 1"),
    (0x6F309AE1, "8d9598feffff", "first typed destination is ebp-0x168"),
    (0x6F309B10, "e87b475300", "first typed decode"),
    (0x6F309B7C, "8d9598feffff", "second typed destination is ebp-0x168"),
    (0x6F309BAB, "e8e0465300", "second typed decode"),
    (0x6F83E2B1, "8d56208bcfe885050000", "descriptor starts at destination +0x20"),
    (0x6F83E88D, "8d87b00000008bce50e855ec80ff", "first descriptor tail dword at +0xb0"),
    (0x6F83E89B, "8d87b40000008bce50e847ec80ff", "second descriptor tail dword at +0xb4"),
    (0x6F83F402, "ffb6b00000008bcfe8c1ed80ff", "writer emits first tail dword"),
    (0x6F83F40F, "ffb6b40000008bcfe8b4ed80ff", "writer emits second tail dword"),
    (0x6F309B4D, "f7856cffffff00010000", "first branch tests bit 8 at ebp-0x94"),
    (0x6F309BE9, "f7856cffffff00010000", "second branch tests the same field"),
    (0x6F309B3C, "c7861006000000000000", "first branch resets local slot to 0"),
    (0x6F309BCA, "c7861006000000000000", "second branch resets local slot to 0"),
    (0x6F309C07, "c7861006000001000000bf01000000", "set local slot and selected record to 1"),
    (0x6F83E414, "e8d7f080ff", "6f83e410 reads one independent dword"),
    (0x6F8755FC, "e8df46ffff", "router calls 6f869ce0"),
    (0x6F869D8D, "6a0b8d8d24faffffe806427eff", "router writes opcode 0x0b"),
    (0x6F869DF6, "8b4e3c85c97414", "send only through a present player stream"),
    (0x6F869E04, "e8d7aa8fff", "send through 6f1648e0"),
    (0x6F863708, "e843d7ffff", "provider event 0 attaches stream"),
    (0x6F863790, "e83b1efeff", "provider event 1 pumps packet"),
    (0x6F861108, "e8f3efffff", "client dispatches opcode 0x0b to 6f860100"),
    (0x6F860155, "83be30010000067d3c", "session state must be below 6"),
    (0x6F860185, "e896c4ffff6a018bcfe87d06ffff", "set session state then queue kind 1"),
)

LOOP_STATIONS = (
    (0x6FA674BC, "3061846fa061846f", "LOOP slots 14 and 15: connect and listen"),
    (0x6F870A20, "6820f2866f51538bcfff503c", "Router registers its callback via slot 15"),
    (0x6F846271, "6689730889430c", "LOOP listener stores port and callback"),
    (0x6F846160, "6639480874098b400485c07ff3", "LOOP connect searches for the listener by port"),
    (0x6F846180, "8b4d0c8bd7ff7514ff7510e8e0e191ff", "forward both callbacks to 6f164370"),
    (0x6F16438A, "e891ecffff", "enter the LOOPCONNECT constructor"),
    (0x6F9639E8, "c0f2156f", "LOOPCONNECT table slot 5"),
    (0x6F15F2D6, "e8253d0000", "slot 5 invokes the local connect worker"),
    (0x6F163015, "e836030000", "local connect worker creates paired streams"),
    (0x6F1633DE, "897e68e80adeffff8b4d14897768", "both streams point to their peer"),
    (0x6F163407, "8bcee862c5ffff8bcfe85bc5ffff", "queue connection notifications at both ends"),
    (0x6F15F998, "6a0056e8e0280000", "connection notification carries event 0"),
    (0x6F86F373, "89473cc7474401000000e84e180000", "Router inserts its own connection record"),
    (0x6F86F2DB, "68701f876fff7520ff751cff751850e8e162fdff", "Router receives through 6f871f70"),
    (0x6F860EC2, "e8093790ff89433c83be4402000000", "client attaches stream before testing session flag"),
    (0x6F860EE7, "e80444ffff", "flag 244 selects the create request"),
    (0x6F85539D, "6a1d8d8d24faffffe8f68b7fff", "create request opcode 0x1d"),
    (0x6F855405, "e8d6f490ff", "send create request over the connected stream"),
    (0x6F871DD4, "c683b400000001", "Router assigns the creator pid 1"),
    (0x6F871E4D, "8a83b40000008b5da08bcb", "read that pid and select the reply stream"),
    (0x6F871E67, "e8d46fffff", "send the create response"),
    (0x6F868EED, "6a028d8d24faffffe8a6507eff", "create response opcode 0x02"),
    (0x6F866D27, "0fb646088bcf50e86d727eff", "write response pid as u8"),
    (0x6F868F55, "e886b98fff", "send create response over the connected stream"),
    (0x6F85F880, "8883b4000000", "client saves the response pid"),
    (0x6F85F90D, "ba040000008bcee807cdffff", "NetClient moves to state 4 before emitting 0x10"),
    (0x6F2DA16A, "33c9e8cf360300", "menu Play clears FAKE slot 0"),
    (0x6F2875EF, "33c9e84a620800", "loadfile clears FAKE slot 0"),
    (0x6F30D85D, "83bc1078020000027511", "reset wrapper accepts only FAKE state 2"),
    (0x6F311D6B, "6a00e8ce090000", "reset requests CNetSession state 0"),
    (0x6F2D3D00, "8b4f10e858bc0300", "MainMenu case 0x15 forwards the event slot"),
    (0x6F1C75C6, "837f1401751e", "CGameWar3EventHandler requires kind 1"),
    (0x6F1C75DC, "8b4f10e87c831400", "CGameWar3EventHandler forwards the event slot"),
    (0x6F30F973, "3bb0100600005e0f8400155300", "countdown send requires local slot match"),
    (0x6F864A95, "83f8047c2683f8067d2183b944020000007418", "NetClient state 4 or 5 and flag 244 required"),
    (0x6F864AB1, "c745fc000000008b493ce87014ffff", "send the countdown opcode with dword 0"),
    (0x6F855FDD, "6a208d8d24faffffe8b67f7fff", "countdown request opcode 0x20"),
    (0x6F866B41, "ff328bf1e886767eff", "write the countdown request dword"),
    (0x6F866074, "e877747eff", "Router reads the countdown request dword"),
    (0x6F872E13, "8b81d400000033d285c00f4ec23bd8750f8b5110", "Router matches its host record"),
    (0x6F87385F, "83bee4000000037525f6c101752083c9018bd0898880000000", "Router sets loaded bit 0 once in state 3"),
    (0x6F86E116, "8a82b40000008d55ff8845ffe869d0ffff", "Router broadcasts 0x08 with the player's pid"),
    (0x6F842692, "8b879c0000008986b00000004883f80f77138b87a00000008986b4000000", "descriptor sources for capacity and flags"),
    (0x6F28377F, "c643100153884311e8a8cee9ff", "request identity name length and byte"),
)

ENTRY_STATIONS = (
    (0x6F85F7B8, "e8f335ffff", "opcode 0x02 decoder is 6f852db0"),
    (0x6F2C3200, "6a006a026a016a0c6a0c", "Skirmish FAKE descriptor argument 6 is zero"),
    (0x6F2C15E8, "c5152c6fcd152c6fd5152c6fdd152c6f", "Skirmish option value jump table"),
    (0x6F2DA1CE, "e83d73feff506a0153568d8e08030000e88de7ffff", "Skirmish Play submits flags returned by 6f2c1510"),
    (0x6F2D89E3, "89068b4528895e0c", "Skirmish stores the owner and request flags"),
    (0x6F2CBF56, "50ff77100fb6470850ff770c", "Skirmish passes the saved flags to session creation"),
    (0x6F2CBF7B, "ba0e000000b973000940e8162e0400", "Skirmish installs GameCreate delivery code 0xe"),
    (0x6F2D30B0, "68302d6f", "Skirmish slot 3 case 0xe jump table entry"),
    (0x6F2D3068, "508bcee8901100005e5dc204", "Skirmish case 0xe calls 6f2d4200"),
    (0x6F2D4204, "ff75088bf18d8e08030000e85cfbffff", "Skirmish forwards event to 6f2d3d70"),
    (0x6F2D3DAF, "745a487428", "Skirmish GameCreate distinguishes kind 0 and 1"),
    (0x6F2D3DF0, "8b4f10e868bb0300", "Skirmish forwards the event slot to countdown"),
    (0x6F008610, "b9e84fbe6fe8066a2700", "constructor target is the loadfile setup singleton"),
    (0x6F27F028, "c706d856976f", "singleton constructor installs CTestGameSetup virtual table"),
    (0x6F9756E4, "c044286f", "CTestGameSetup slot 3 dispatches the observer event"),
    (0x6F28773F, "c785d4feffff00000000c785d8feffff01000000", "ordinary map request starts with words 0 and 1"),
    (0x6F28775E, "b9e84fbe6f50e8a7fdffff", "loadfile map branch calls 6f287510 on that singleton"),
    (0x6F285F20, "c7815c020000ffffffffc78160020000ffffffff", "loadfile initializes overrides to -1"),
    (0x6F282DDB, "f6410c01b8000000000f94c08d048534000000", "default loadfile options are 0x34 or 0x38"),
    (0x6F2820C0, "8b895c020000b80100000083f9ff0f45c1c3", "loadfile default request value is 1"),
    (0x6F281394, "e8371a0000506a028bcfe81d0d0000506a0c6a0c", "loadfile FAKE takes flags from 6f282dd0"),
    (0x6F287604, "ffb76c0300008bcf6a006a006a02e8b9b7ffff508bcfe8a1aaffff505657", "loadfile submits owner and request flags"),
    (0x6F285133, "89068b4528895e0c", "store setup owner and request flags"),
    (0x6F285176, "6a00ff3633d2b964000940e81a9c0800", "loadfile registers setup owner at code 0"),
    (0x6F284514, "d544286fde44286f", "CTestGameSetup dispatch table codes 0 and 1"),
    (0x6F28412C, "e8cffcffff", "CTestGameSetup code 0 invokes session creation worker"),
    (0x6F283EF6, "50ff77100fb6470850ff770c", "loadfile passes the saved flags to session creation"),
    (0x6F283F0A, "e811f4ffff85c00f84dc0100006a00ff37ba01000000b973000940e876ae0800", "loadfile normal branch registers GameCreate at code 1"),
    (0x6F2846EB, "8d8f28010000e89afeffff", "CTestGameSetup code 1 runs the GameCreate worker"),
    (0x6F284610, "8b4f10e848b30800", "loadfile kind 1 forwards the event slot to countdown"),
    (0x6F28456D, "ff7610ba03000000b97e00094057e820a80800", "CTestGameSetup forwards key 0x4009007e"),
    (0x6F2846C0, "6a016a016a03568d4f198ad0518d4f34e8fb0f0000", "GameCreate installs world observers with mode 3"),
    (0x6F285982, "ba904f286feb21", "nonzero mode selects world start callback 6f284f90"),
    (0x6F2859AA, "576a00b97e000940e869930800", "register selected world start callback at key 0x4009007e"),
    (0x6F285041, "b904000000e84547060033d28d4a01e8cb1406008b0d3842be6fe8802ff4ff", "successful slot initialization selects CLoading and starts the world"),
    (0x6F1CE622, "8bc8e8d7c8feff", "allocate separate CGameWar3EventHandler"),
    (0x6F1CE650, "89355043be6f", "store CGameWar3EventHandler singleton"),
    (0x6F965DD8, "30751c6f", "CGameWar3EventHandler slot 3"),
    (0x6F1CD637, "894624", "CGameWar3EventHandler flags are stored on the owner"),
    (0x6F1CD643, "897e38", "CGameWar3EventHandler second branch input is stored on the owner"),
    (0x6F983D08, "707c2d6f", "CMainMenu entry consumes loadfile"),
    (0x6F9836DC, "001f2d6f", "CLoading slot 3 dispatches observer codes"),
    (0x6F983708, "407b2d6f", "CLoading virtual slot 14 can report local load completion"),
    (0x6F9837AC, "30d42b6f", "CLoading slot 55 prepares the screen"),
    (0x6F2BD990, "e8cb1b05005053ba010000008983f4010000b97e000940e8f4130500", "CLoading publishes key 0x4009007e at its saved local slot"),
    (0x6F2D7B43, "83b96801000001750ee84f60ffff", "CLoading slot 14 requires mode 1 to call completion"),
    (0x6F2CDBC9, "8b8ef4010000e81c110400", "completion caller forwards the load screen slot"),
)


SLOT_AND_COMPLETION_STATIONS = (
    (0x6F2C32BC, "8bc8e87df8fbff", "Skirmish preloads the GameSetup slot band"),
    (0x6F28143F, "8bc8e8fa160000", "loadfile preloads the GameSetup slot band"),
    (0x6F285F45, "c7816402000001000000", "loadfile initializes the slot-band capacity input to 1"),
    (0x6F282B56, "c7471401000000e8de010000", "rebuild enables broadcast before collecting slots"),
    (0x6F282BAB, "884729", "rebuild writes the input capacity byte"),
    (0x6F282D7F, "8b063b4344740e", "active slot collection stops at the world capacity"),
    (0x6F28584A, "e891c9ffff85c07519", "GameCreate checks for the GameSetup object"),
    (0x6F28586C, "8bc8e81d120000", "GameCreate broadcasts the existing GameSetup band"),
    (0x6F286AA6, "837f14007460", "broadcast requires GS +0x14"),
    (0x6F286ADF, "8d5718", "broadcast passes GS +0x18 as the serializer input"),
    (0x6F286AF1, "e8bac9ffff8b572c8d8d78ffffffe87c870800", "serialize then submit for GS +0x2c"),
    (0x6F2834B0, "e91bf85b00", "band serializer tail call"),
    (0x6F842D74, "e8e7efffff81bd68ffffff800000007745", "cap serialized band at 128 bytes"),
    (0x6F841D6F, "8a43048845fcff75fce823c280ff", "emit band count as a byte"),
    (0x6F841D95, "8b500803d6e8c100000083c609", "emit entries at stride 9"),
    (0x6F841DA9, "ff730c8bcfe81dc480ff", "emit band +0x0c dword"),
    (0x6F841DB3, "0fb643108bcf50e8e1c180ff0fb643118bcf50e8d5c180ff", "emit band +0x10 and +0x11 bytes"),
    (0x6F841E66, "e8d5ffffff0fb646088bcf50e829c180ff", "entry serializer appends byte +8"),
    (0x6F30F296, "3bb1100600007540", "set-band path requires local slot match"),
    (0x6F30F2A6, "83be8c02000000742f", "set-band path requires slot +0x28c"),
    (0x6F30F2B1, "e89a1a53000fb707b980000000663bc1771b", "try provider send before the local copy"),
    (0x6F30F2C4, "668986f40100008d4702508d86f6010000", "local copy writes length and payload"),
    (0x6F840D53, "b90e000000e853e280ff85c07408568bc8e8b7110100", "provider lookup then forward"),
    (0x6F851F23, "8b89b40200008b015dff602c", "send delegates to NetClient component slot 11"),
    (0x6FA67904, "f043866f", "NetClient component slot 11 targets 6f8643f0"),
    (0x6F864434, "8b863001000083f8047c3783f8067d3283be44020000007429", "NetClient send requires state 4 or 5 and flag 244"),
    (0x6F86445D, "e85e9a95ff8b8e480100008d9578ffffff8b493ce83a25ffff", "send copied band through the local connection"),
    (0x6F856A5D, "6a258d8d24faffffe836757fff", "send setup as wire opcode 0x25"),
    (0x6F873970, "83bfe4000000030f8d7b000000", "Router setup handler requires pre-start state"),
    (0x6F873994, "8db700010000508bcee81ea594ff", "Router stores the setup blob"),
    (0x6F8739C1, "3bf3740e", "Router skips the sender when broadcasting setup"),
    (0x6F8600AE, "83b930010000067d168b49588d8578ffffff50e8da06ffff", "client opcode 0x09 forwards the blob before state 6"),
    (0x6F8507F3, "6a19e886c2ffff", "SLOTINFO becomes record 0x19"),
    (0x6F31094D, "694e1004030000", "GameSetup callback selects the event slot"),
    (0x6F310961, "0fb74614663bc2771b50668981f40100008d4616508d81f6010000", "GameSetup callback writes the length and blob"),
    (0x6F310808, "c7840b8c02000001000000", "GameCreate enables the local slot write gate"),
    (0x6F85F923, "0fb683b400000057506a01e87d0bffff", "creator NetClient pid enters the kind 1 GameCreate record"),
    (0x6F310822, "8a42188d8b900200008845fc8d421950ff75fce82666ffff", "GameCreate inserts the pid and identity in the slot table"),
    (0x6F306E80, "8adffecb0fb6c3", "participant table starts the mapping with pid minus 1"),
    (0x6F306F05, "80cb80", "participant table sets bit 7 of the mapped byte"),
    (0x6F306F3B, "885f368ac3", "participant table stores and returns the mapped byte"),
    (0x6F2806DA, "33d233c066898598feffffe8d6d30800", "world initialization reads the band from slot 0"),
    (0x6F30DAE2, "83b978020000017c300fb781f4010000ba80000000663bc27717", "read requires record state at least 1 and copies at most 128 bytes"),
    (0x6F28071B, "e8a02d000085c00f85e4030000", "valid decoded band skips the reconstruction arm"),
    (0x6F2834D0, "8b560485d274f50fb646113bc277ed", "reject zero record count or capacity above count"),
    (0x6F280851, "b001", "reconstruction starts candidate pid iteration at 1"),
    (0x6F280868, "e8b3d708008885c7c3ffff3cff0f8430010000", "only a successful pid lookup fills an occupied human slot"),
    (0x6F30E041, "5381c19002000003cee841e5ffff", "lookup uses the CNetSession slot participant table"),
    (0x6F30C59F, "8a4036", "lookup returns the mapped player byte"),
    (0x6F280AD7, "e8d429000033d28d8d98feffffe897eb0800", "reconstruction arm writes the reserialized band to slot 0"),
    (0x6F30F6B9, "668981f40100008d4602508d81f6010000", "reconstruction writes length and payload"),
    (0x6F280B67, "e8a419000085c00f8455fcffff", "apply the band and branch to failure on rejection"),
    (0x6F2825AA, "0fb64611398534ffffff0f85890300008b8528ffffff3b46040f857a030000", "require matching active and total counts before player writes"),
    (0x6F2D1F1A, "e881bcffff", "CLoading dispatch code 2 calls completion"),
    (0x6F2D1F27, "e984390000", "CLoading dispatch code 1 goes through the budget handler"),
    (0x6F2D59B0, "e8eb81ffff", "budget handler completion branch"),
    (0x6F983720, "f06b2d6f", "CLoading slot 20 targets 6f2d6bf0"),
    (0x6F2D6BF0, "83b968010000017505e8a26fffff", "CLoading slot 20 completes in mode 1"),
    (0x6F983724, "b0772d6f", "CLoading slot 21 targets 6f2d77b0"),
    (0x6F2D77B6, "81781001020000751783b96801000001750ee8d363ffff", "CLoading slot 21 completes on event 0x201 in mode 1"),
    (0x6F2CDBAE, "83bee4010000007412e8540d040085c074096a028bcee8e7960100", "closed full-scale gates jump directly to the completion report"),
)


def require(condition, description):
    if not condition:
        raise SystemExit(f"FAIL: {description}")


def load_archives(lines):
    bodies = {}
    assembly = {}
    for job_name, raw_name in ARCHIVES:
        job = (EVIDENCE / "jobs" / job_name).read_bytes()
        raw = (EVIDENCE / "raw" / raw_name).read_bytes()
        lines.append(f"job {job_name} sha256={hashlib.sha256(job).hexdigest()}")
        lines.append(f"raw {raw_name} sha256={hashlib.sha256(raw).hexdigest()}")
        results = json.loads(raw)["results"]
        require([result["call"] for result in results] == json.loads(job)["calls"], raw_name)
        for entry in results:
            response = entry["result"]
            nonempty = False
            require(not response.get("isError"), f"{raw_name}: {entry['call']}")
            for block in response["content"]:
                if block["type"] != "text":
                    continue
                report = json.loads(block["text"])
                require(report["subject"]["digest"]["sha256"] == SUBJECT, raw_name)
                payload = report["normalized_result"]
                tool = entry["call"]["tool"]
                if tool == "batch_decompile":
                    for item in payload["items"]:
                        require(item["status"] == "ok" and item["pseudocode"].strip(), item["address"])
                        bodies[item["address"]] = item["pseudocode"]
                    nonempty = bool(payload["items"])
                elif tool == "procedure_assembly":
                    assembly[entry["call"]["args"]["procedure"]] = payload
                    nonempty = bool(payload.strip())
                else:
                    # An empty callers list has no bearing on virtual dispatch.
                    nonempty = isinstance(payload, list)
            require(nonempty, f"{raw_name}: {entry['call']}")
    return bodies, assembly


def check_rea(lines):
    bodies, assembly = load_archives(lines)
    references = (
        ("0x6f84cb60", "FUN_6f83f010", "FUN_6f850ab0"),
        ("0x6f84c1c0", "FUN_6f83ee70", "FUN_6f850ab0"),
        ("0x6f850810", "FUN_6f84cb60(0x1b,&param_1)",),
        ("0x6f8504b0", "FUN_6f84c1c0(0x10,",),
        ("0x6f869ce0", "FUN_6f04dfa0(0xb);", "FUN_6f1648e0"),
    )
    for addr, *tokens in references:
        lines.append(addr)
        for token in tokens:
            matched = next((line.strip() for line in bodies[addr].splitlines() if token in line), "")
            require(matched, f"{addr}: {token}")
            lines.append(f"  {matched}")
    for addr, expected in (("0x6f84cb60", "6f83f010"), ("0x6f84c1c0", "6f83ee70")):
        require(f"CALL 0x{expected}" in assembly[addr], addr)
        require("CALL 0x6f850ab0" in assembly[addr], addr)


def check_pe(lines):
    pe = runpy.run_path(str(EVIDENCE / "parsers/e0344_local_player_chain.py"))
    data = Path(pe["GAME"]).read_bytes()
    require(hashlib.sha256(data).hexdigest() == SUBJECT, "Game.dll hash")
    _, sections = pe["pe_sections"](data)

    def read(addr, size):
        offset = pe["va_to_off"](sections, addr)
        return data[offset:offset + size]

    lines.append("")
    spans = (*STATIONS, *LOOP_STATIONS, *ENTRY_STATIONS, *SLOT_AND_COMPLETION_STATIONS)
    for addr, hex_bytes, description in spans:
        expected = bytes.fromhex(hex_bytes)
        actual = read(addr, len(expected))
        require(actual == expected, f"{addr:#010x}: {actual.hex()} != {hex_bytes}")
        lines.append(f"{addr:#010x}  {hex_bytes:<28} {description}")

    for opcode, handler in ((2, 0x6F85F790), (4, 0x6F860610), (11, 0x6F860100)):
        index = read(0x6F861408 + opcode - 1, 1)[0]
        target = struct.unpack("<I", read(0x6F861370 + index * 4, 4))[0]
        block = read(target, 16)
        call = block.index(0xE8)
        actual_handler = target + call + 5 + struct.unpack_from("<i", block, call + 1)[0]
        require(actual_handler == handler, f"cb2 opcode {opcode:#x}")
        lines.append(f"cb2 opcode {opcode:#04x} -> {target:#010x} -> {handler:#010x}")

    require(-0x168 + 0x20 + 0xB4 == -0x94, "descriptor flag destination")
    lines.append("typed destination ebp-0x168 + descriptor 0x20 + field 0xb4 = ebp-0x94")
    lines.append(f"PASS: {len(spans)} PE byte spans and 3 cb2 dispatch entries")


def main():
    args = argparse.ArgumentParser(description=__doc__)
    mode = args.add_mutually_exclusive_group(required=True)
    mode.add_argument("--write", action="store_true")
    mode.add_argument("--check", action="store_true")
    options = args.parse_args()
    lines = ["E-0342 supplements I, J and K: local start records and LOOP (v4, 2026-12-29)",
             f"Game.dll sha256={SUBJECT}"]
    check_rea(lines)
    check_pe(lines)
    generated = ("\n".join(lines) + "\n").encode("utf-8")
    if options.write:
        OUT.write_bytes(generated)
    else:
        require(OUT.read_bytes() == generated, "summary differs from generated bytes")
    print(lines[-1])
    print(f"{OUT.name} sha256={hashlib.sha256(generated).hexdigest()}")


if __name__ == "__main__":
    main()
