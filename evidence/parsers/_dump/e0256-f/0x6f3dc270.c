
void FUN_6f3dc270(float param_1,uint *param_2,uint *param_3)

{
  undefined4 uVar1;
  float *pfVar2;
  uint uVar3;
  uint uVar4;
  undefined4 *puVar5;
  undefined4 *puVar6;
  float local_10;
  float local_c;
  float local_8;
  
  FUN_6f02a4b0("ReviveBaseFactor",0);
  FUN_6f02a4b0("ReviveLevelFactor",0);
  FUN_6f667a20();
  uVar1 = FUN_6f053b90();
  uVar1 = FUN_6f0527e0(uVar1);
  pfVar2 = (float *)FUN_6f0529d0(uVar1);
  local_8 = *pfVar2;
  FUN_6f02a4b0("ReviveMaxFactor",0);
  if (param_1 <= local_8) {
    FUN_6f02a4b0("ReviveMaxFactor",0);
    pfVar2 = &local_10;
  }
  else {
    param_1 = local_8;
    pfVar2 = &param_1;
  }
  local_8 = *pfVar2;
  pfVar2 = &local_8;
  puVar5 = &DAT_6fb593ec;
  FUN_6f669fc0(pfVar2,&DAT_6fb593ec);
  FUN_6f053b90();
  FUN_6f0527e0(pfVar2);
  FUN_6f0529d0(puVar5);
  puVar5 = &DAT_6fbb81e8;
  FUN_6f052af0(&DAT_6fbb81e8);
  FUN_6f052f30(puVar5);
  FUN_6f053b90();
  pfVar2 = (float *)FUN_6f0527e0(puVar5);
  local_c = *pfVar2;
  uVar3 = FUN_6f052f30();
  uVar4 = FUN_6f02a380(0);
  if (uVar3 < uVar4) {
    uVar4 = uVar3;
  }
  *param_2 = uVar4;
  FUN_6f02a4b0("ReviveBaseLumberFactor",0);
  FUN_6f02a4b0("ReviveLumberLevelFactor",0);
  FUN_6f667a20();
  uVar1 = FUN_6f053b90();
  uVar1 = FUN_6f0527e0(uVar1);
  pfVar2 = (float *)FUN_6f0529d0(uVar1);
  param_1 = *pfVar2;
  FUN_6f02a4b0("ReviveMaxFactor",0);
  if (local_10 <= param_1) {
    FUN_6f02a4b0("ReviveMaxFactor",0);
    pfVar2 = &local_c;
  }
  else {
    pfVar2 = &param_1;
  }
  param_1 = *pfVar2;
  puVar5 = &param_1;
  puVar6 = &DAT_6fb593ec;
  FUN_6f671320(puVar5,&DAT_6fb593ec);
  FUN_6f053b90();
  FUN_6f0527e0(puVar5);
  FUN_6f0529d0(puVar6);
  puVar5 = &DAT_6fbb81e8;
  FUN_6f052af0(&DAT_6fbb81e8);
  FUN_6f052f30(puVar5);
  FUN_6f053b90();
  puVar5 = (undefined4 *)FUN_6f0527e0(puVar5);
  param_2 = (uint *)*puVar5;
  uVar3 = FUN_6f052f30();
  uVar4 = FUN_6f02a380(0);
  if (uVar3 < uVar4) {
    uVar4 = uVar3;
  }
  *param_3 = uVar4;
  return;
}

