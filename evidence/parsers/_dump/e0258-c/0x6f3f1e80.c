
int FUN_6f3f1e80(void)

{
  int iVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e6991;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f3f9720(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar1 = FUN_6f04d150(0,s___AVCAbilityHarvest___6fb8f330,0xfffffffe);
  local_8 = 0;
  if (iVar1 != 0) {
    FUN_6f3cb700();
  }
  ExceptionList = local_10;
  return iVar1;
}

