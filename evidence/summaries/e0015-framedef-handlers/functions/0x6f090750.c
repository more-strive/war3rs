// rea decompile_all
// name: FUN_6f090750
// address: 0x6f090750
// body: available
// range: 0x6f090750-0x6f0907ee inclusive
// non_contiguous: false
// provider: Ghidra 12.1.4 (ghidra)
// analysis_profile: 36728beeb0f8ebd0bcf098af528a24506c896388317013cd274a8ae989ab53dd
// limitations: The session serves operations only after Ghidra reports default auto-analysis complete; incomplete analysis does not expose partial results.; The imported Program and temporary project are ephemeral and deleted on close. Annotation operations edit session database metadata; original executable bytes are never written.; Cancelling an active Ghidra request terminates its ephemeral database and discards session annotations. The selected target remains open; the next provider query imports the original artifact again.; Default-space addresses use lowercase 0x-prefixed hexadecimal; other address spaces use <percent-encoded-space>:0x<hex>.; Windows Ghidra P0 accepts native x86, x86-64, ARMNT (Thumb-2) and ARM64 PE applications and DLLs, and explicitly selected raw 6502 images; managed, hostile, sensitive, and mutable-path targets are unsupported.; The Windows bridge uses authenticated IPv4 loopback because Node path-based IPC does not expose Java AF_UNIX sockets; the endpoint file contains no bearer token.; Windows sessions require the matching packaged Windows x64 native addon, local NTFS targets and runtimes, and Windows 10 or later. Native handles enforce path admission, private DACLs, and Job Object ownership automatically.; The Ghidra Program references PDB Game.pdb (GUID 216e6167-7e0f-44dd-b414-b618b4e5bef5, age (hex) 1, signature unknown, version RSDS); Ghidra reports load state unknown. Original names and types may be missing; an empty name search does not prove a procedure is absent. Use list_procedures and address-based analysis to inspect recovered functions. REA does not admit a caller-selected PDB companion.; Pseudocode is Ghidra decompiler output, not original source and not text-equivalent to Hopper output.; External functions and functions without an analyzable body return null; other decompiler failures remain explicit.
// pseudocode: provider-specific; not original source


int * FUN_6f090750(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)

{
  code *pcVar1;
  int *piVar2;
  int iVar3;
  int in_ECX;
  undefined4 local_8;
  
  local_8 = 0;
  pcVar1 = *(code **)(in_ECX + 0x100);
  if (pcVar1 == (code *)0x0) {
    FUN_6f0516f0();
    pcVar1 = (code *)FUN_6f090e30(&local_8);
  }
  piVar2 = (int *)(*pcVar1)(param_2);
  FUN_6f095a50(param_3,piVar2,param_4);
  FUN_6f091430();
  iVar3 = (**(code **)(*piVar2 + 0xdc))(param_3,local_8);
  if (iVar3 == 0) {
    (**(code **)(*piVar2 + 0xd8))(1);
    return (int *)0x0;
  }
  return piVar2;
}

