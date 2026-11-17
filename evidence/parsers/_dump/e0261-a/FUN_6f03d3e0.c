
void FUN_6f03d3e0(float param_1,float *param_2,undefined4 param_3,int param_4,float *param_5,
                 uint param_6,int param_7,int param_8)

{
  float fVar1;
  int iVar2;
  int iVar3;
  float *pfVar4;
  uint *puVar5;
  undefined4 *puVar6;
  int *in_ECX;
  float *pfVar7;
  uint uVar8;
  int *piVar9;
  undefined4 local_24;
  undefined4 local_20;
  int local_1c;
  int local_18;
  int local_14;
  int local_10;
  int local_8;
  
  local_14 = DAT_6fbb82bc;
  iVar2 = FUN_6f037350();
  local_10 = iVar2;
  iVar3 = FUN_6f037350();
  local_8 = iVar3;
  FUN_6f03b250(1);
  local_20 = 0;
  local_24 = 0;
  FUN_6f11a280(&local_24,iVar2);
  FUN_6f115d70(iVar3,1);
  if (param_6 != 0) {
    FUN_6f11a380(1);
    FUN_6f11a500(1);
  }
  if (param_8 != 0) {
    FUN_6f11a240(param_8);
  }
  if (param_7 == 0) {
    FUN_6f11a3e0(1);
  }
  if (*param_2 == DAT_6fb59478) {
    FUN_6f11a450(1);
  }
  local_1c = *(uint *)(iVar3 + 0x90) +
             (-(uint)((*(uint *)(iVar3 + 0x90) & 0x7f800000) != 0) & 0x2800000);
  local_18 = *(uint *)(local_10 + 0x90) +
             (-(uint)((*(uint *)(local_10 + 0x90) & 0x7f800000) != 0) & 0x2800000);
  pfVar4 = (float *)(local_14 + 0x80);
  pfVar7 = param_5;
  if (*pfVar4 <= *param_5 && *param_5 != *pfVar4) {
    pfVar7 = pfVar4;
  }
  fVar1 = *pfVar7;
  uVar8 = ~((int)((int)fVar1 + 0xfd000000U ^ (uint)fVar1) >> 0x1f) & (int)fVar1 + 0xfd800000U;
  param_6 = uVar8;
  FUN_6f10c690(&param_6);
  param_6 = uVar8;
  FUN_6f11d6b0(&param_6);
  piVar9 = &local_18;
  FUN_6f0529d0(&local_1c);
  puVar5 = (uint *)FUN_6f0529d0(piVar9);
  uVar8 = *puVar5;
  param_1 = (float)(~((int)(uVar8 + 0xfd000000 ^ uVar8) >> 0x1f) & uVar8 + 0xfd800000);
  puVar6 = &param_1;
  if (param_1 <= DAT_6fb593e8) {
    puVar6 = &DAT_6fb593e8;
  }
  param_1 = (float)*puVar6;
  FUN_6f11da90(1,0,0,0,0,0,0);
  FUN_6f11d7f0(&param_1);
  FUN_6f118440();
  iVar2 = (**(code **)(*in_ECX + 0x14))();
  if (param_4 != 0) {
    iVar2 = param_4;
  }
  FUN_6f039030(param_3,iVar2);
  return;
}

