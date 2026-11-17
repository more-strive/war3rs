
float * FUN_6f1095f0(float *param_1,undefined4 param_2,int param_3,undefined4 param_4,int param_5)

{
  undefined4 uVar1;
  float *pfVar2;
  
  FUN_6f0528b0(param_4);
  if (ABS(*param_1) < DAT_6fb59394) {
    *param_1 = DAT_6fbb81d4;
  }
  if (param_3 != param_5) {
    uVar1 = FUN_6f053b90();
    uVar1 = FUN_6f0527e0(uVar1);
    pfVar2 = (float *)FUN_6f0529d0(uVar1);
    *param_1 = *pfVar2;
  }
  return param_1;
}

