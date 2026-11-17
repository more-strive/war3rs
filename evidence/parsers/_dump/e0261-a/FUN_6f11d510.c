
void FUN_6f11d510(int param_1)

{
  int in_ECX;
  undefined4 local_34;
  undefined4 local_30;
  int local_2c;
  undefined4 local_24;
  undefined4 uStack_20;
  undefined4 uStack_1c;
  undefined4 uStack_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  uint local_8;
  
  local_8 = DAT_6fb6a774 ^ (uint)&stack0xfffffffc;
  local_34 = 0x5e70726f;
  local_2c = 0x63702670 - (uint)(param_1 != 0);
  local_30 = 0x60706375;
  local_14 = 0;
  local_c = 0xffffffff;
  local_10 = 0xffffffff;
  local_24 = 0;
  uStack_20 = 0;
  uStack_1c = 0;
  uStack_18 = 0;
  if (*(int **)(in_ECX + 0x30) != (int *)0x0) {
    (**(code **)(**(int **)(in_ECX + 0x30) + 0x20))(&local_34);
  }
  FUN_6f771125();
  return;
}

