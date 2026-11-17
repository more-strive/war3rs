
int FUN_6f5be9e0(void)

{
  int iVar1;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f919411;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  FUN_6f5c7870(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  iVar1 = FUN_6f04d150(0,s___AVCAbilityGraveyard___6fba5acc,0xfffffffe);
  local_8 = 0;
  if (iVar1 != 0) {
    FUN_6f59bcd0();
  }
  ExceptionList = local_10;
  return iVar1;
}

