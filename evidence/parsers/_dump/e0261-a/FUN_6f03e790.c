
void FUN_6f03e790(float *param_1,float *param_2,undefined4 param_3,undefined4 param_4,int param_5,
                 float *param_6,int param_7,float *param_8)

{
  float fVar1;
  undefined4 *puVar2;
  float *pfVar3;
  float *pfVar4;
  int iVar5;
  int *in_ECX;
  uint uVar6;
  uint local_20;
  uint local_1c;
  float local_18;
  float local_14;
  uint local_10;
  uint local_c;
  undefined4 local_8;
  
  local_8 = FUN_6f037350();
  iVar5 = DAT_6fbb82bc;
  local_14 = *param_2;
  local_18 = *param_1;
  param_1 = (float *)DAT_6fbb8238;
  puVar2 = (undefined4 *)FUN_6f0527e0(&DAT_6fbb81e4);
  param_1 = (float *)*puVar2;
  pfVar3 = (float *)FUN_6f0528b0(&param_1);
  pfVar4 = (float *)FUN_6f0529d0(&param_1);
  if ((*pfVar4 <= local_18) && (pfVar4 = &local_18, *pfVar3 <= local_18 && local_18 != *pfVar3)) {
    pfVar4 = pfVar3;
  }
  local_18 = *pfVar4;
  pfVar3 = (float *)FUN_6f0528b0(&param_1);
  pfVar4 = (float *)FUN_6f0529d0(&param_1);
  if ((*pfVar4 <= local_14) && (pfVar4 = &local_14, *pfVar3 <= local_14 && local_14 != *pfVar3)) {
    pfVar4 = pfVar3;
  }
  local_14 = *pfVar4;
  FUN_6f0528b0(DAT_6fbb82bc + 0x70);
  local_c = ~((int)(local_c + 0xfd000000 ^ local_c) >> 0x1f) & local_c + 0xfd800000;
  FUN_6f0528b0(DAT_6fbb82bc + 0x6c);
  local_20 = ~((int)(local_10 + 0xfd000000 ^ local_10) >> 0x1f) & local_10 + 0xfd800000;
  local_1c = local_c;
  FUN_6f03b250(1);
  FUN_6f11a280(&local_20,0);
  FUN_6f115d70(local_8,1);
  pfVar4 = (float *)(iVar5 + 0x80);
  if (*pfVar4 <= *param_6 && *param_6 != *pfVar4) {
    param_6 = pfVar4;
  }
  fVar1 = *param_6;
  uVar6 = ~((int)((int)fVar1 + 0xfd000000U ^ (uint)fVar1) >> 0x1f) & (int)fVar1 + 0xfd800000U;
  param_6 = (float *)uVar6;
  FUN_6f10c690(&param_6);
  param_6 = (float *)uVar6;
  FUN_6f11d6b0(&param_6);
  pfVar4 = param_8;
  fVar1 = *param_8;
  param_2 = (float *)(~((int)((int)fVar1 + 0xfd000000U ^ (uint)fVar1) >> 0x1f) &
                     (int)fVar1 + 0xfd800000U);
  puVar2 = &param_2;
  if ((float)param_2 <= DAT_6fb593e8) {
    puVar2 = &DAT_6fb593e8;
  }
  param_2 = (float *)*puVar2;
  FUN_6f11da90(1,0,0,0,0,0,0);
  FUN_6f11d7f0(&param_2);
  if (param_7 == 0) {
    FUN_6f11a3e0(1);
  }
  if (*pfVar4 == DAT_6fb59478) {
    FUN_6f11a450(1);
  }
  FUN_6f118440();
  iVar5 = (**(code **)(*in_ECX + 0x14))();
  if (param_5 != 0) {
    iVar5 = param_5;
  }
  FUN_6f039010(param_3,iVar5);
  FUN_6f039030(param_4,iVar5);
  return;
}

