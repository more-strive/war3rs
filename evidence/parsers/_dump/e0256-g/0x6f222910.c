
undefined4 FUN_6f222910(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)

{
  uint uVar1;
  float *pfVar2;
  undefined4 uVar3;
  undefined4 uVar4;
  int in_ECX;
  uint uVar5;
  float local_20;
  float local_1c;
  undefined1 local_18 [8];
  float local_10;
  float local_c;
  float local_8;
  
  uVar1 = *(uint *)(in_ECX + 0x24);
  if (uVar1 == 0) {
    return 0;
  }
  uVar5 = 0;
  local_c = DAT_6fbb81d4;
  local_1c = DAT_6fbb81d4;
  if (uVar1 != 0) {
    do {
      pfVar2 = (float *)FUN_6f0529d0(*(int *)(in_ECX + 0x28) + uVar5 * 8 + 4);
      uVar5 = uVar5 + 1;
      local_1c = *pfVar2;
      local_c = local_1c;
    } while (uVar5 < uVar1);
  }
  local_20 = DAT_6fbb81d4;
  uVar4 = DAT_6fbc5fb0;
  local_c = local_1c;
  uVar3 = FUN_6f0528b0(&local_20);
  uVar4 = FUN_6f8806a0(local_18,uVar3,uVar4);
  FUN_6f0529d0(uVar4);
  uVar5 = 0;
  local_8 = DAT_6fbb81d4;
  if (uVar1 != 0) {
    do {
      pfVar2 = (float *)FUN_6f0529d0(*(int *)(in_ECX + 0x28) + uVar5 * 8 + 4);
      local_8 = *pfVar2;
      if (local_10 < local_8) break;
      uVar5 = uVar5 + 1;
    } while (uVar5 < uVar1);
  }
  uVar4 = FUN_6f630f20(param_2,param_3,param_4);
  return uVar4;
}

