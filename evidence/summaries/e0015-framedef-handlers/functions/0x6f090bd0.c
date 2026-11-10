// rea decompile_all
// name: FUN_6f090bd0
// address: 0x6f090bd0
// body: available
// range: 0x6f090bd0-0x6f090bf9 inclusive
// range: 0x6f090c00-0x6f090c8e inclusive
// non_contiguous: true
// provider: Ghidra 12.1.4 (ghidra)
// analysis_profile: 36728beeb0f8ebd0bcf098af528a24506c896388317013cd274a8ae989ab53dd
// limitations: The session serves operations only after Ghidra reports default auto-analysis complete; incomplete analysis does not expose partial results.; The imported Program and temporary project are ephemeral and deleted on close. Annotation operations edit session database metadata; original executable bytes are never written.; Cancelling an active Ghidra request terminates its ephemeral database and discards session annotations. The selected target remains open; the next provider query imports the original artifact again.; Default-space addresses use lowercase 0x-prefixed hexadecimal; other address spaces use <percent-encoded-space>:0x<hex>.; Windows Ghidra P0 accepts native x86, x86-64, ARMNT (Thumb-2) and ARM64 PE applications and DLLs, and explicitly selected raw 6502 images; managed, hostile, sensitive, and mutable-path targets are unsupported.; The Windows bridge uses authenticated IPv4 loopback because Node path-based IPC does not expose Java AF_UNIX sockets; the endpoint file contains no bearer token.; Windows sessions require the matching packaged Windows x64 native addon, local NTFS targets and runtimes, and Windows 10 or later. Native handles enforce path admission, private DACLs, and Job Object ownership automatically.; The Ghidra Program references PDB Game.pdb (GUID 216e6167-7e0f-44dd-b414-b618b4e5bef5, age (hex) 1, signature unknown, version RSDS); Ghidra reports load state unknown. Original names and types may be missing; an empty name search does not prove a procedure is absent. Use list_procedures and address-based analysis to inspect recovered functions. REA does not admit a caller-selected PDB companion.; Pseudocode is Ghidra decompiler output, not original source and not text-equivalent to Hopper output.; External functions and functions without an analyzable body return null; other decompiler failures remain explicit.
// pseudocode: provider-specific; not original source


undefined4 FUN_6f090bd0(void)

{
  int *piVar1;
  int iVar2;
  int iVar3;
  undefined4 *puVar4;
  undefined4 uVar5;
  int *in_ECX;
  int in_EDX;
  
  if ((in_EDX != 0) && (in_ECX != (int *)0x0)) {
    for (; in_EDX != 0; in_EDX = in_EDX + -1) {
      puVar4 = (undefined4 *)FUN_6f092050(*in_ECX);
      if (puVar4 == (undefined4 *)0x0) {
        iVar2 = *in_ECX;
        uVar5 = Ordinal_590(iVar2);
        puVar4 = (undefined4 *)FUN_6f091800(uVar5,0,0);
        *puVar4 = uVar5;
        iVar3 = puVar4[5];
        if (iVar3 != iVar2) {
          if (iVar3 != 0) {
            Ordinal_403(iVar3,"D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h"
                        ,0xad7,0);
          }
          uVar5 = Ordinal_507(iVar2,
                              "D:\\BuildServer\\3\\work-git\\warcraft3-repository\\Storm\\H\\stpl.h"
                              ,0xad8);
          puVar4[5] = uVar5;
        }
      }
      puVar4[6] = in_ECX[1];
      piVar1 = in_ECX + 2;
      in_ECX = in_ECX + 3;
      puVar4[7] = *piVar1;
    }
    return 1;
  }
  return 0;
}

