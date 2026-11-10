// rea decompile_all
// name: FUN_6f090d60
// address: 0x6f090d60
// body: available
// range: 0x6f090d60-0x6f090dfd inclusive
// non_contiguous: false
// provider: Ghidra 12.1.4 (ghidra)
// analysis_profile: 36728beeb0f8ebd0bcf098af528a24506c896388317013cd274a8ae989ab53dd
// limitations: The session serves operations only after Ghidra reports default auto-analysis complete; incomplete analysis does not expose partial results.; The imported Program and temporary project are ephemeral and deleted on close. Annotation operations edit session database metadata; original executable bytes are never written.; Cancelling an active Ghidra request terminates its ephemeral database and discards session annotations. The selected target remains open; the next provider query imports the original artifact again.; Default-space addresses use lowercase 0x-prefixed hexadecimal; other address spaces use <percent-encoded-space>:0x<hex>.; Windows Ghidra P0 accepts native x86, x86-64, ARMNT (Thumb-2) and ARM64 PE applications and DLLs, and explicitly selected raw 6502 images; managed, hostile, sensitive, and mutable-path targets are unsupported.; The Windows bridge uses authenticated IPv4 loopback because Node path-based IPC does not expose Java AF_UNIX sockets; the endpoint file contains no bearer token.; Windows sessions require the matching packaged Windows x64 native addon, local NTFS targets and runtimes, and Windows 10 or later. Native handles enforce path admission, private DACLs, and Job Object ownership automatically.; The Ghidra Program references PDB Game.pdb (GUID 216e6167-7e0f-44dd-b414-b618b4e5bef5, age (hex) 1, signature unknown, version RSDS); Ghidra reports load state unknown. Original names and types may be missing; an empty name search does not prove a procedure is absent. Use list_procedures and address-based analysis to inspect recovered functions. REA does not admit a caller-selected PDB companion.; Pseudocode is Ghidra decompiler output, not original source and not text-equivalent to Hopper output.; External functions and functions without an analyzable body return null; other decompiler failures remain explicit.
// pseudocode: provider-specific; not original source


void FUN_6f090d60(void)

{
  int iVar1;
  undefined4 *puVar2;
  undefined4 uVar3;
  int in_ECX;
  undefined4 in_EDX;
  
  puVar2 = (undefined4 *)FUN_6f06b030(in_ECX);
  if (puVar2 == (undefined4 *)0x0) {
    uVar3 = Ordinal_590();
    puVar2 = (undefined4 *)FUN_6f0693f0(uVar3,0,0);
    *puVar2 = uVar3;
    iVar1 = puVar2[5];
    if (iVar1 != in_ECX) {
      if (iVar1 != 0) {
        Ordinal_403(iVar1,"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h",
                    0xad7,0);
      }
      uVar3 = Ordinal_507();
      puVar2[5] = uVar3;
    }
  }
  if (puVar2[7] != 0) {
    Ordinal_403(puVar2[7],"FrameDef.cpp",0x1b6,0);
  }
  uVar3 = Ordinal_507(in_EDX,"FrameDef.cpp",0x1b7);
  puVar2[7] = uVar3;
  return;
}

