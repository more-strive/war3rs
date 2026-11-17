
void FUN_6f03f020(uint param_1,undefined4 param_2)

{
  undefined4 uVar1;
  undefined4 *puVar2;
  undefined4 *puVar3;
  undefined4 local_2c;
  undefined4 local_28;
  undefined1 local_24 [4];
  undefined1 local_20 [4];
  uint local_1c;
  uint local_18;
  undefined1 local_c [4];
  uint local_8;
  
  FUN_6f037350();
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_1c = ~((int)(local_8 + 0xfd000000 ^ local_8) >> 0x1f) & local_8 + 0xfd800000;
  local_18 = ~((int)(param_1 + 0xfd000000 ^ param_1) >> 0x1f) & param_1 + 0xfd800000;
  local_8 = local_1c;
  uVar1 = FUN_6f10d790(local_c);
  FUN_6f03ebf0(local_24,uVar1);
  puVar2 = (undefined4 *)FUN_6f0528b0(local_20);
  puVar3 = (undefined4 *)FUN_6f0528b0(local_24);
  local_2c = *puVar3;
  local_28 = *puVar2;
  FUN_6f10bf00(&local_2c,param_2);
  return;
}

