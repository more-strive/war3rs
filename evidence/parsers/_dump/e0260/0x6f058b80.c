
void FUN_6f058b80(void)

{
  undefined4 *in_ECX;
  int *in_EDX;
  undefined **local_34;
  undefined4 local_30;
  undefined4 local_2c;
  undefined4 local_28;
  undefined4 local_24;
  undefined4 local_20;
  undefined4 local_1c;
  undefined4 local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  puStack_c = &LAB_6f8b0f48;
  local_10 = ExceptionList;
  local_14 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  ExceptionList = &local_10;
  local_24 = *in_ECX;
  local_20 = in_ECX[1];
  local_1c = in_ECX[2];
  local_18 = in_ECX[3];
  local_30 = 0;
  local_28 = 0;
  local_34 = CKeyEvent::vftable;
  local_8 = 0;
  local_2c = 0x40060064;
  (**(code **)(*in_EDX + 0x10))(&local_34,local_14);
  ExceptionList = local_10;
  FUN_6f771125();
  return;
}

