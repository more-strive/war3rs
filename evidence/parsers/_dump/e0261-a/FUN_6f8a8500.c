
void FUN_6f8a8500(int *param_1,int *param_2)

{
  int *piVar1;
  int *piVar2;
  float *pfVar3;
  undefined4 *puVar4;
  undefined4 local_1c;
  undefined4 local_18;
  undefined4 local_14;
  undefined4 local_10;
  undefined4 local_c;
  undefined4 local_8;
  
  piVar1 = param_1;
  pfVar3 = (float *)(**(code **)(*param_1 + 300))(&param_1);
  piVar2 = param_2;
  if (DAT_6fbb8248 < *pfVar3) {
    if (piVar1[0x65] == 1) {
      FUN_6f677900(param_2,piVar1);
      return;
    }
    puVar4 = &local_1c;
    (**(code **)(*param_2 + 0xb8))(puVar4);
    FUN_6f03b720(puVar4);
    local_10 = local_1c;
    local_c = local_18;
    local_8 = local_14;
    FUN_6f8ad6e0(piVar1,0xd000f,0,&local_10,&local_c);
    FUN_6f677900(piVar2,piVar1);
  }
  return;
}

