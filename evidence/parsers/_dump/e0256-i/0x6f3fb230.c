
uint FUN_6f3fb230(void)

{
  undefined4 uVar1;
  float *pfVar2;
  uint uVar3;
  uint uVar4;
  undefined4 *puVar5;
  float local_14;
  float local_10;
  undefined4 local_c;
  float local_8;
  
  FUN_6f02a4b0("ReviveBaseFactor",0);
  FUN_6f02a4b0("ReviveLevelFactor",0);
  FUN_6f667a20();
  uVar1 = FUN_6f053b90();
  uVar1 = FUN_6f0527e0(uVar1);
  pfVar2 = (float *)FUN_6f0529d0(uVar1);
  local_8 = *pfVar2;
  FUN_6f02a4b0("ReviveMaxFactor",0);
  if (local_10 <= local_8) {
    FUN_6f02a4b0("ReviveMaxFactor",0);
    pfVar2 = &local_14;
  }
  else {
    local_10 = local_8;
    pfVar2 = &local_10;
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
  puVar5 = (undefined4 *)FUN_6f0527e0(puVar5);
  local_c = *puVar5;
  uVar3 = FUN_6f052f30();
  uVar4 = FUN_6f02a380(0);
  if (uVar3 < uVar4) {
    uVar4 = uVar3;
  }
  return uVar4;
}

