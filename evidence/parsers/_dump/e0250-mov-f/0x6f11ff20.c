
undefined4
FUN_6f11ff20(undefined4 *param_1,float *param_2,undefined4 param_3,float *param_4,float *param_5,
            float *param_6)

{
  float fVar1;
  undefined4 uVar2;
  float *pfVar3;
  float *pfVar4;
  undefined1 *puVar5;
  undefined *puVar6;
  undefined4 local_1c;
  undefined4 local_18 [3];
  undefined1 local_c [4];
  undefined1 local_8 [4];
  
  local_1c = *param_1;
  local_18[0] = param_1[1];
  uVar2 = FUN_6f0527e0(local_18);
  FUN_6f0527e0(&local_1c);
  FUN_6f0529d0(uVar2);
  if (DAT_6fbb81d4 < *param_2) {
    puVar6 = &DAT_6fbc6a48;
    FUN_6f0527e0(param_2);
    pfVar3 = (float *)FUN_6f0527e0(puVar6);
    if (*pfVar3 <= (float)param_1) {
      FUN_6f054290();
      pfVar3 = (float *)FUN_6f052af0(param_2);
      *param_6 = *pfVar3;
      FUN_6f053ff0();
      pfVar3 = (float *)FUN_6f0527e0(local_8);
      pfVar4 = (float *)FUN_6f0527e0(local_8);
      fVar1 = *pfVar3;
      *param_5 = *pfVar4;
      param_5[1] = fVar1;
      FUN_6f0527e0(param_3);
      FUN_6f0527e0(param_2);
      pfVar3 = (float *)FUN_6f0527e0(local_8);
      *param_4 = *pfVar3;
      puVar5 = local_c;
      FUN_6f0527e0(local_8);
      pfVar3 = (float *)FUN_6f0528b0(puVar5);
      param_4[1] = *pfVar3;
      return 1;
    }
  }
  fVar1 = DAT_6fbb81d4;
  *param_5 = DAT_6fbb81d4;
  param_5[1] = fVar1;
  *param_4 = fVar1;
  param_4[1] = fVar1;
  *param_6 = DAT_6fbb81d4;
  return 1;
}

