"""E-0229/E-0250: pin the local classic CUnit's initial life inputs."""

from probe_e0308_hero_static import EXPECTED_GAME_SHA256, GAME_DLL_REL, PeImage


def main():
    pe = PeImage(GAME_DLL_REL)
    assert pe.sha256 == EXPECTED_GAME_SHA256
    print(f"Game.dll SHA-256 {pe.sha256}")
    assert pe.cstr(0x6FA4AF54) == "HP"
    pins = {
        0x6F6699A6: "push 0x6fa4af54",
        0x6F6699B7: "mov ecx, dword ptr [esi + 0x80]",
        0x6F64F4C7: "call 0x6f695b40",
        0x6F64F4D0: "mov dword ptr [ebx + 0x80], eax",
        0x6F695B43: "lea eax, [ecx + 0x26c]",
        0x6F695B50: "call 0x6f68fb30",
        0x6F64D4FB: "mov eax, dword ptr [ecx + 0x80]",
        0x6F64D53D: "call 0x6f64d4a0",
        0x6F64D546: "mov eax, dword ptr [edi + 0x29c]",
        0x6F64D558: "call 0x6f0527e0",
        0x6F64D566: "call 0x6f054060",
        0x6F05406A: "push 0x6fb593ec",
        0x6F05406F: "call 0x6f0529d0",
        0x6F054078: "call 0x6f053a90",
        0x6F65AEB4: "call 0x6f1c3330",
        0x6F65AED5: "call 0x6f64d530",
        0x6F65AEE4: "mov dword ptr [ebx + 0x3c], eax",
        0x6F65AEE7: "mov dword ptr [ebx + 0x38], eax",
        0x6F6350D0: "call dword ptr [edx + 0x144]",
        0x6F6350DE: "call dword ptr [edx + 0x124]",
        0x6F67B393: "add ecx, 0x98",
        0x6F67B39A: "jmp 0x6f03b030",
        0x6F67B329: "lea ecx, [esi + 0x98]",
        0x6F67B333: "call 0x6f03afb0",
    }
    for address, expected in pins.items():
        actual = pe.dis(address, 15)[0][4]
        assert actual == expected, (hex(address), actual, expected)
        print(f"{address:#x} {actual}")
    assert pe.f32(0x6FB593EC) == 0.5
    print("0x6fa4af54 HP; 0x6fb593ec 0.5f")


if __name__ == "__main__":
    main()
