// rea decompile_all
// name: FUN_6f090440
// address: 0x6f090440
// body: available
// range: 0x6f090440-0x6f0904b9 inclusive
// non_contiguous: false
// provider: Ghidra 12.1.4 (ghidra)
// analysis_profile: 36728beeb0f8ebd0bcf098af528a24506c896388317013cd274a8ae989ab53dd
// limitations: The session serves operations only after Ghidra reports default auto-analysis complete; incomplete analysis does not expose partial results.; The imported Program and temporary project are ephemeral and deleted on close. Annotation operations edit session database metadata; original executable bytes are never written.; Cancelling an active Ghidra request terminates its ephemeral database and discards session annotations. The selected target remains open; the next provider query imports the original artifact again.; Default-space addresses use lowercase 0x-prefixed hexadecimal; other address spaces use <percent-encoded-space>:0x<hex>.; Windows Ghidra P0 accepts native x86, x86-64, ARMNT (Thumb-2) and ARM64 PE applications and DLLs, and explicitly selected raw 6502 images; managed, hostile, sensitive, and mutable-path targets are unsupported.; The Windows bridge uses authenticated IPv4 loopback because Node path-based IPC does not expose Java AF_UNIX sockets; the endpoint file contains no bearer token.; Windows sessions require the matching packaged Windows x64 native addon, local NTFS targets and runtimes, and Windows 10 or later. Native handles enforce path admission, private DACLs, and Job Object ownership automatically.; The Ghidra Program references PDB Game.pdb (GUID 216e6167-7e0f-44dd-b414-b618b4e5bef5, age (hex) 1, signature unknown, version RSDS); Ghidra reports load state unknown. Original names and types may be missing; an empty name search does not prove a procedure is absent. Use list_procedures and address-based analysis to inspect recovered functions. REA does not admit a caller-selected PDB companion.; Pseudocode is Ghidra decompiler output, not original source and not text-equivalent to Hopper output.; External functions and functions without an analyzable body return null; other decompiler failures remain explicit.
// pseudocode: provider-specific; not original source


void FUN_6f090440(void)

{
  int *piVar1;
  int iVar2;
  uint uVar3;
  int in_ECX;
  int *piVar4;
  
  while (piVar1 = *(int **)(in_ECX + 8), 0 < (int)piVar1) {
    if (piVar1[2] != 0) {
      Ordinal_403(piVar1[2],
                  "d:\\buildserver\\3\\work-git\\warcraft3-repository\\engine\\source\\framedef\\IFrameDef.h"
                  ,0x3f,0);
    }
    if (piVar1[3] != 0) {
      Ordinal_403(piVar1[3],
                  "d:\\buildserver\\3\\work-git\\warcraft3-repository\\engine\\source\\framedef\\IFrameDef.h"
                  ,0x40,0);
    }
    iVar2 = *piVar1;
    if (iVar2 != 0) {
      uVar3 = piVar1[1];
      if ((int)uVar3 < 1) {
        piVar4 = (int *)~uVar3;
      }
      else {
        piVar4 = (int *)((int)piVar1 + (uVar3 - *(int *)(iVar2 + 4)));
      }
      *piVar4 = iVar2;
      *(int *)(*piVar1 + 4) = piVar1[1];
      *piVar1 = 0;
      piVar1[1] = 0;
    }
    Ordinal_403(piVar1,s___AUTABCHAINNODE___6fb7c984,0xfffffffe,0);
  }
  return;
}

