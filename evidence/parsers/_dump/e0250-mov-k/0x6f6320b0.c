
float10 FUN_6f6320b0(undefined4 param_1,undefined4 param_2,undefined4 param_3)

{
  float fVar1;
  int iVar2;
  float10 fVar3;
  undefined4 local_8;
  
  fVar3 = (float10)FUN_6f76fab0(param_1,param_2,param_3);
  fVar1 = (float)fVar3;
  iVar2 = FUN_6f76e630(param_1,param_2,fVar1);
  if (iVar2 == 0) {
    return (float10)fVar1;
  }
  if (local_8 < fVar1) {
    return (float10)fVar1;
  }
  return (float10)local_8;
}

