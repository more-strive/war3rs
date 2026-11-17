
void FUN_6f496060(byte param_1)

{
  uint uVar1;
  undefined4 *in_ECX;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8f9f28;
  local_10 = ExceptionList;
  uVar1 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  *in_ECX = CAgent::vftable;
  local_8 = 0;
  FUN_6f055de0(uVar1);
  local_8 = 0xffffffff;
  FUN_6f055de0();
  if ((param_1 & 1) != 0) {
    Ordinal_403();
  }
  ExceptionList = local_10;
  return;
}

