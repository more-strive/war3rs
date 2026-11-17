
int FUN_6f3f1f60(void)

{
  int iVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8e69f1;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f3f9740(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar1 = FUN_6f04d150(0,s___AVCAbilityHarvestLumber___6fb8f30c,0xfffffffe);
  local_8 = 0;
  if (iVar1 != 0) {
    FUN_6f3cb8a0();
  }
  ExceptionList = local_10;
  return iVar1;
}

