
undefined4 FUN_6f284350(int param_1)

{
  uint uVar1;
  int *in_ECX;
  undefined **local_20;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8ceb98;
  local_10 = ExceptionList;
  uVar1 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  if (*(int *)(param_1 + 0x14) != 1) {
    in_ECX[0x29] = *(int *)(param_1 + 0x14);
    local_1c = 0;
    local_18 = 5;
    local_14 = 0;
    local_20 = CNetGlueGameSetup::CEventDistFileComplete::vftable;
    local_8 = 0;
    (**(code **)(*in_ECX + 0x10))(&local_20,uVar1);
  }
  ExceptionList = local_10;
  return 1;
}

