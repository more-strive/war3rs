
void FUN_6f1e9470(undefined4 param_1,undefined4 param_2,undefined4 param_3,undefined4 param_4)

{
  int *piVar1;
  undefined4 uVar2;
  
  piVar1 = (int *)FUN_6f1d1550();
  if (piVar1 == (int *)0x0) {
    return;
  }
  uVar2 = (**(code **)(*piVar1 + 100))();
  FUN_6f1e94b0(piVar1,uVar2,0,param_2,param_3,param_4);
  return;
}

