
undefined4 FUN_6f03e260(uint *param_1,undefined4 param_2,float param_3,int param_4)

{
  uint uVar1;
  int iVar2;
  undefined4 *puVar3;
  undefined4 uVar4;
  undefined1 *puVar5;
  float *pfVar6;
  undefined1 local_18 [8];
  undefined4 local_10;
  float local_c;
  float local_8;
  
  iVar2 = FUN_6f037350();
  uVar1 = *param_1;
  param_1 = (uint *)(~((int)(uVar1 + 0xfd000000 ^ uVar1) >> 0x1f) & uVar1 + 0xfd800000);
  local_10 = *(undefined4 *)(iVar2 + 0x90);
  puVar3 = (undefined4 *)FUN_6f0529d0(&local_10);
  param_1 = (uint *)*puVar3;
  FUN_6f0527e0(&param_1);
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  param_3 = (float)(~((int)((int)param_3 + 0xfd000000U ^ (uint)param_3) >> 0x1f) &
                   (int)param_3 + 0xfd800000U);
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  if (param_4 == 0) {
    puVar5 = (undefined1 *)(iVar2 + 0x78);
  }
  else {
    uVar4 = FUN_6f10d790(&param_2);
    FUN_6f03ebf0(local_18,uVar4);
    puVar5 = local_18;
  }
  FUN_6f053660(puVar5);
  local_8 = param_3;
  if (local_c <= param_3) {
    pfVar6 = (float *)FUN_6f0528b0(&local_c);
    if (DAT_6fb59398 <= ABS(*pfVar6)) {
      return 0;
    }
  }
  return 1;
}

