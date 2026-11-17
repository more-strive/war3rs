
undefined4
FUN_6f03baf0(uint *param_1,uint *param_2,uint param_3,undefined4 param_4,int param_5,
            undefined4 param_6,undefined4 param_7,undefined4 param_8,undefined4 param_9,
            undefined4 param_10,int param_11)

{
  uint uVar1;
  float *pfVar2;
  float *pfVar3;
  int iVar4;
  float *in_ECX;
  uint *in_EDX;
  float *pfVar5;
  float local_44;
  float local_40;
  float local_3c;
  float local_38;
  uint local_34;
  uint local_30;
  uint *local_2c;
  uint local_28;
  uint local_24 [2];
  uint local_1c;
  uint local_18;
  uint local_14;
  uint local_10;
  uint local_c;
  undefined1 local_8 [4];
  
  iVar4 = DAT_6fbb82bc;
  pfVar5 = (float *)(DAT_6fbb82bc + 0x6c);
  local_2c = in_EDX;
  FUN_6f0528b0(pfVar5);
  local_c = ~((int)(local_c + 0xfd000000 ^ local_c) >> 0x1f) & local_c + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_30 = ~((int)(local_1c + 0xfd000000 ^ local_1c) >> 0x1f) & local_1c + 0xfd800000;
  local_34 = local_c;
  local_1c = local_30;
  FUN_6f0529d0(&DAT_6fb59464);
  local_44 = *in_ECX;
  local_40 = in_ECX[1];
  local_3c = in_ECX[2];
  local_38 = in_ECX[3];
  pfVar2 = (float *)FUN_6f0528b0(local_8);
  pfVar3 = pfVar5;
  if ((*pfVar5 <= local_40) && (pfVar3 = &local_40, *pfVar2 <= local_40 && local_40 != *pfVar2)) {
    pfVar3 = pfVar2;
  }
  local_40 = *pfVar3;
  pfVar3 = (float *)FUN_6f0528b0(local_8);
  if ((*pfVar5 <= local_38) && (pfVar5 = &local_38, *pfVar3 <= local_38 && local_38 != *pfVar3)) {
    pfVar5 = pfVar3;
  }
  local_38 = *pfVar5;
  pfVar2 = (float *)FUN_6f0528b0(local_8);
  pfVar5 = (float *)(iVar4 + 0x70);
  pfVar3 = pfVar5;
  if ((*(float *)(iVar4 + 0x70) <= local_44) &&
     (pfVar3 = &local_44, *pfVar2 <= local_44 && local_44 != *pfVar2)) {
    pfVar3 = pfVar2;
  }
  local_44 = *pfVar3;
  pfVar3 = (float *)FUN_6f0528b0(local_8);
  if ((*pfVar5 <= local_3c) && (pfVar5 = &local_3c, *pfVar3 <= local_3c && local_3c != *pfVar3)) {
    pfVar5 = pfVar3;
  }
  local_3c = *pfVar5;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_18 = ~((int)(local_18 + 0xfd000000 ^ local_18) >> 0x1f) & local_18 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_14 = ~((int)(local_14 + 0xfd000000 ^ local_14) >> 0x1f) & local_14 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_10 = ~((int)(local_10 + 0xfd000000 ^ local_10) >> 0x1f) & local_10 + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  uVar1 = *param_2;
  local_28 = ~((int)(uVar1 + 0xfd000000 ^ uVar1) >> 0x1f) & uVar1 + 0xfd800000;
  local_24[0] = param_3 & 0xffffff | param_3 << 0x18;
  if (param_11 == -1) {
    param_11 = 0x20;
  }
  iVar4 = FUN_6f11b410(&local_28,local_24,param_10,param_8,param_9,param_11,param_6,param_7,param_4,
                       param_5 == 0);
  if (iVar4 == 0) {
    return 0;
  }
  FUN_6f0529d0(DAT_6fbb82bc + 0x6c);
  *local_2c = param_3;
  FUN_6f0529d0(DAT_6fbb82bc + 0x70);
  *param_1 = param_3;
  return 1;
}

