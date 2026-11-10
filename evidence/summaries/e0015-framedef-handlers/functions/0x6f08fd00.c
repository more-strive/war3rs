// rea decompile_all
// name: FUN_6f08fd00
// address: 0x6f08fd00
// body: available
// range: 0x6f08fd00-0x6f08fd8f inclusive
// non_contiguous: false
// provider: Ghidra 12.1.4 (ghidra)
// analysis_profile: 36728beeb0f8ebd0bcf098af528a24506c896388317013cd274a8ae989ab53dd
// limitations: The session serves operations only after Ghidra reports default auto-analysis complete; incomplete analysis does not expose partial results.; The imported Program and temporary project are ephemeral and deleted on close. Annotation operations edit session database metadata; original executable bytes are never written.; Cancelling an active Ghidra request terminates its ephemeral database and discards session annotations. The selected target remains open; the next provider query imports the original artifact again.; Default-space addresses use lowercase 0x-prefixed hexadecimal; other address spaces use <percent-encoded-space>:0x<hex>.; Windows Ghidra P0 accepts native x86, x86-64, ARMNT (Thumb-2) and ARM64 PE applications and DLLs, and explicitly selected raw 6502 images; managed, hostile, sensitive, and mutable-path targets are unsupported.; The Windows bridge uses authenticated IPv4 loopback because Node path-based IPC does not expose Java AF_UNIX sockets; the endpoint file contains no bearer token.; Windows sessions require the matching packaged Windows x64 native addon, local NTFS targets and runtimes, and Windows 10 or later. Native handles enforce path admission, private DACLs, and Job Object ownership automatically.; The Ghidra Program references PDB Game.pdb (GUID 216e6167-7e0f-44dd-b414-b618b4e5bef5, age (hex) 1, signature unknown, version RSDS); Ghidra reports load state unknown. Original names and types may be missing; an empty name search does not prove a procedure is absent. Use list_procedures and address-based analysis to inspect recovered functions. REA does not admit a caller-selected PDB companion.; Pseudocode is Ghidra decompiler output, not original source and not text-equivalent to Hopper output.; External functions and functions without an analyzable body return null; other decompiler failures remain explicit.
// pseudocode: provider-specific; not original source


void FUN_6f08fd00(void)

{
  int iVar1;
  uint uVar2;
  undefined4 *in_ECX;
  int *piVar3;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8b3ea6;
  local_10 = ExceptionList;
  uVar2 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  *in_ECX = TSHashTable<SIMPLEFRAMENAMECREATEHANDLER,HASHKEY_STR>::vftable;
  local_8 = 1;
  FUN_6f091570(1);
  FUN_6f08fab0(uVar2);
  FUN_6f092900();
  iVar1 = in_ECX[2];
  if (iVar1 != 0) {
    uVar2 = in_ECX[3];
    if ((int)uVar2 < 1) {
      piVar3 = (int *)~uVar2;
    }
    else {
      piVar3 = (int *)((int)in_ECX + uVar2 + (8 - *(int *)(iVar1 + 4)));
    }
    *piVar3 = iVar1;
    *(undefined4 *)(in_ECX[2] + 4) = in_ECX[3];
    in_ECX[2] = 0;
    in_ECX[3] = 0;
  }
  ExceptionList = local_10;
  return;
}

