
void FUN_6f6b57d0(undefined4 *param_1,undefined4 param_2)

{
  undefined4 uVar1;
  int *in_ECX;
  float10 fVar2;
  undefined4 local_10;
  undefined4 local_c;
  float local_8;
  
  FUN_6f6b5890(param_1);
  fVar2 = (float10)FUN_6f76fab0(*param_1,param_1[1],0);
  local_10 = *param_1;
  local_c = param_1[1];
  local_8 = (float)fVar2;
  FUN_6f773840(&local_10);
  FUN_6f774030(1);
  (**(code **)in_ECX[0x22])(param_1 + 0x14,1);
  if (param_1[0x19] == 0) {
    uVar1 = 0;
  }
  else {
    uVar1 = (**(code **)(*in_ECX + 0xc4))();
  }
  FUN_6f6b6700(param_1 + 2,param_2,uVar1);
  FUN_6f18eb80(FUN_6f6b78c0,in_ECX,0);
  return;
}

