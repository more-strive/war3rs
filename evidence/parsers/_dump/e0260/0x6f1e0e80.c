
void FUN_6f1e0e80(void)

{
  int *piVar1;
  undefined **local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8c05e8;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  piVar1 = (int *)FUN_6f34f3a0(local_14);
  local_30 = 0;
  local_28 = 0;
  local_34 = CKeyEvent::vftable;
  local_2c = 0x40060064;
  local_24 = 0x200;
  local_8 = 0;
  (**(code **)(*piVar1 + 0xc))(&local_34);
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

