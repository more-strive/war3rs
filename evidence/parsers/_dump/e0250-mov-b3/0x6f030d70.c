
bool FUN_6f030d70(undefined4 param_1,int param_2)

{
  undefined4 uVar1;
  int iVar2;
  int iVar3;
  uint local_28;
  uint local_24;
  int local_20;
  int local_1c;
  uint local_18;
  uint local_14;
  void *local_10;
  undefined1 *puStack_c;
  undefined4 local_8;
  
  local_8 = 0xffffffff;
  puStack_c = &LAB_6f8afd68;
  local_10 = ExceptionList;
  ExceptionList = &local_10;
  local_1c = FUN_6f107740(DAT_6fb6a774 ^ (uint)&stack0xfffffffc);
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_14 = ~((int)(local_14 + 0xfd000000 ^ local_14) >> 0x1f) & local_14 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_24 = local_14;
  local_28 = ~((int)(local_18 + 0xfd000000 ^ local_18) >> 0x1f) & local_18 + 0xfd800000;
  local_18 = local_28;
  if (param_2 != 0) {
    FUN_6f03eb50(1);
  }
  iVar2 = local_1c;
  local_20 = local_1c;
  uVar1 = *(undefined4 *)(local_1c + 0xd4);
  *(undefined4 *)(local_1c + 0xd4) = 1;
  local_8 = 0;
  local_1c = uVar1;
  iVar3 = FUN_6f0f5a80(&local_28,param_1);
  if (param_2 != 0) {
    FUN_6f03eb50(0);
  }
  *(undefined4 *)(iVar2 + 0xd4) = uVar1;
  ExceptionList = local_10;
  return iVar3 == 0;
}

