
undefined4 FUN_6f056300(undefined4 param_1,undefined4 param_2)

{
  int *piVar1;
  undefined4 uVar2;
  undefined4 *in_ECX;
  
  if (in_ECX[2] != 0) {
    in_ECX[1] = in_ECX[1] + 1;
    uVar2 = FUN_6f056340(param_1,param_2);
    piVar1 = in_ECX + 1;
    *piVar1 = *piVar1 + -1;
    if (*piVar1 == 0) {
      (**(code **)*in_ECX)();
    }
    return uVar2;
  }
  return 0;
}

