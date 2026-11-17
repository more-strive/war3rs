
void FUN_6f10cce0(float *param_1,undefined4 *param_2)

{
  float fVar1;
  short sVar2;
  undefined4 *puVar3;
  undefined4 uVar4;
  int in_ECX;
  undefined4 *puVar5;
  undefined1 local_24 [16];
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  if ((*(byte *)(*(int *)(in_ECX + 0x98) + 0x37) & 1) == 0) {
    FUN_6f0faed0(&DAT_6fb66df0);
    return;
  }
  local_14 = param_2[1];
  local_10 = *param_2;
  fVar1 = *param_1;
  if (DAT_6fb593f0 <= fVar1) {
    if (DAT_6fbb81d8 <= fVar1) {
      sVar2 = 3 - (ushort)(fVar1 < DAT_6fb59418);
    }
    else {
      sVar2 = 1;
    }
  }
  else {
    sVar2 = 0;
  }
  local_c = local_14;
  local_8 = local_10;
  if (sVar2 == 1) {
    puVar3 = (undefined4 *)FUN_6f0528b0(&DAT_6fbb81d8);
    local_14 = *puVar3;
    puVar3 = (undefined4 *)FUN_6f0528b0(&DAT_6fbb81d8);
    local_10 = *puVar3;
  }
  else {
    if (sVar2 == 2) {
      puVar3 = (undefined4 *)FUN_6f0528b0(&DAT_6fbb81d8);
      puVar5 = &DAT_6fbb81d8;
    }
    else {
      if (sVar2 != 3) goto LAB_6f10ce05;
      puVar3 = (undefined4 *)FUN_6f0528b0(&DAT_6fbb81dc);
      puVar5 = &DAT_6fbb81dc;
    }
    local_14 = *puVar3;
    puVar3 = (undefined4 *)FUN_6f0528b0(puVar5);
    local_10 = *puVar3;
    puVar3 = (undefined4 *)FUN_6f0529d0(&DAT_6fbb81d8);
    local_c = *puVar3;
    puVar3 = (undefined4 *)FUN_6f0529d0(&DAT_6fbb81d8);
    local_8 = *puVar3;
  }
LAB_6f10ce05:
  uVar4 = FUN_6f041c60(local_24,&local_14);
  FUN_6f0faed0(uVar4);
  return;
}

